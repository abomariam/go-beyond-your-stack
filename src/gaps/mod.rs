use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    coaching::{CoachError, nonblank},
    profiles::{ProfileInput, ProfileSkill, SavedProfile, SkillLevel},
    skill_catalog::{matching_name, skills},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Analysis {
    pub(crate) goal: String,
    requirements: Vec<Requirement>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PracticeGap<'a> {
    pub id: &'a str,
    pub skill: &'a str,
    target_level: SkillLevel,
    remaining_outcome: &'a str,
    rationale: &'a str,
}

impl Analysis {
    pub(crate) fn practice_gaps(&self) -> Vec<PracticeGap<'_>> {
        self.requirements
            .iter()
            .filter_map(|requirement| {
                Some(PracticeGap {
                    id: &requirement.id,
                    skill: &requirement.skill,
                    target_level: requirement.target_level,
                    remaining_outcome: requirement.remaining_outcome.as_deref()?,
                    rationale: &requirement.rationale,
                })
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Requirement {
    id: String,
    catalog_id: Option<i64>,
    skill: String,
    target_level: SkillLevel,
    status: Coverage,
    evidence: Vec<ProfileSkill>,
    experience_quote: Option<String>,
    rationale: String,
    remaining_outcome: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Coverage {
    Met,
    Partial,
    Missing,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Changes {
    evidence_quote: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    goal: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    experience: Option<String>,
    skills: Vec<SkillChange>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SkillChange {
    name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    level: Option<SkillLevel>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Candidate {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    catalog_id: Option<i64>,
    skill: String,
    target_level: SkillLevel,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    transfer_skills: Option<Vec<usize>>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    experience_quote: Option<String>,
    rationale: String,
    remaining_outcome: String,
}

impl Changes {
    pub(crate) fn apply(
        self,
        profile: &SavedProfile,
        latest: &str,
    ) -> Result<Option<(ProfileInput, bool)>, CoachError> {
        let quote = nonblank(self.evidence_quote)?;
        if !latest.contains(&quote) {
            return Err(CoachError::InvalidReply(
                "profile correction does not quote the current learner message",
            ));
        }
        let mut current = profile.profile.clone();
        if let Some(goal) = self.goal {
            current.goal = nonblank(goal)?;
        }
        if let Some(experience) = self.experience {
            let experience = experience.trim();
            if experience.contains('\0') {
                return Err(CoachError::InvalidReply(
                    "profile correction contains invalid experience text",
                ));
            }
            current.experience = (!experience.is_empty()).then(|| experience.to_owned());
        }

        let mut changed = HashSet::new();
        for change in self.skills {
            let name = nonblank(change.name)?;
            let (catalog_id, name) = skill_identity(&name, None)?;
            if !changed.insert(skill_key(catalog_id, &name)) {
                return Err(CoachError::InvalidReply("profile correction repeats a skill"));
            }
            let existing = current
                .skills
                .iter()
                .position(|skill| same_skill(skill, catalog_id, &name));
            match (existing, change.level) {
                (Some(position), Some(level)) => current.skills[position].level = level,
                (Some(position), None) => {
                    current.skills.remove(position);
                }
                (None, Some(level)) => current.skills.push(ProfileSkill {
                    catalog_id,
                    name,
                    level,
                }),
                (None, None) => {
                    return Err(CoachError::InvalidReply(
                        "profile correction tries to remove a skill that is not on the profile",
                    ));
                }
            }
        }
        let prior_unknown =
            current.skills.is_empty() && (profile.prior_skills_unknown || !profile.profile.skills.is_empty());
        Ok((current != profile.profile).then_some((current, prior_unknown)))
    }
}

pub(crate) fn validate_analysis(profile: &ProfileInput, proposals: Vec<Candidate>) -> Result<Analysis, CoachError> {
    if proposals.is_empty() {
        return Err(CoachError::InvalidReply("gap analysis lists no goal requirements"));
    }
    let mut seen = BTreeMap::new();
    let mut requirements = Vec::with_capacity(proposals.len());
    for proposal in proposals {
        let requirement = proposal.validate(profile)?;
        if let Some(&index) = seen.get(&requirement.id) {
            if requirements.get(index) != Some(&requirement) {
                return Err(CoachError::InvalidReply(
                    "gap analysis contains conflicting requirements for the same skill",
                ));
            }
        } else {
            seen.insert(requirement.id.clone(), requirements.len());
            requirements.push(requirement);
        }
    }
    Ok(Analysis {
        goal: profile.goal.clone(),
        requirements,
    })
}

impl Candidate {
    fn validate(self, profile: &ProfileInput) -> Result<Requirement, CoachError> {
        let name = nonblank(self.skill)?;
        let (catalog_id, skill) = skill_identity(&name, self.catalog_id)?;
        let id = skill_key(catalog_id, &skill);
        let mut indexes: BTreeSet<_> = self.transfer_skills.unwrap_or_default().into_iter().collect();
        if indexes.iter().any(|&index| index >= profile.skills.len()) {
            return Err(CoachError::InvalidReply(
                "gap analysis references a skill that is not on the profile",
            ));
        }
        let matched = profile
            .skills
            .iter()
            .enumerate()
            .find(|(_, known)| same_skill(known, catalog_id, &skill));
        if let Some((index, _)) = matched {
            indexes.insert(index);
        }
        let evidence: Vec<_> = indexes.into_iter().map(|index| profile.skills[index].clone()).collect();
        let experience_quote = self.experience_quote.map(nonblank).transpose()?;
        if let Some(quote) = &experience_quote
            && !profile
                .experience
                .as_ref()
                .is_some_and(|experience| experience.contains(quote))
        {
            return Err(CoachError::InvalidReply(
                "gap analysis quotes text that is absent from the saved experience",
            ));
        }
        let status = if matched.is_some_and(|(_, known)| known.level >= self.target_level) {
            Coverage::Met
        } else if !evidence.is_empty() || experience_quote.is_some() {
            Coverage::Partial
        } else {
            Coverage::Missing
        };
        Ok(Requirement {
            id,
            catalog_id,
            skill,
            target_level: self.target_level,
            status,
            evidence,
            experience_quote,
            rationale: nonblank(self.rationale)?,
            remaining_outcome: (status != Coverage::Met)
                .then(|| nonblank(self.remaining_outcome))
                .transpose()?,
        })
    }
}

pub(crate) fn relevant_catalog(profile: &ProfileInput, latest: &str) -> Vec<Value> {
    let context = format!("{} {latest}", profile.goal).to_lowercase();
    let terms: HashSet<_> = context
        .split(|c: char| !c.is_alphanumeric() && !matches!(c, '+' | '#' | '.'))
        .filter(|word| !word.is_empty())
        .map(|word| word.trim_matches('.'))
        .collect();
    let mut relevant = BTreeSet::new();
    for skill in skills() {
        let name = skill.name.to_lowercase();
        if profile.skills.iter().any(|known| known.catalog_id == Some(skill.id))
            || terms.contains(name.as_str())
            || (name.contains(' ') && context.contains(&name))
        {
            relevant.insert(skill.id);
        }
    }
    let seeds = relevant.clone();
    for skill in skills() {
        if skill.parent_id.is_some_and(|parent| seeds.contains(&parent)) {
            relevant.insert(skill.id);
        }
        if seeds.contains(&skill.id)
            && let Some(parent) = skill.parent_id
        {
            relevant.insert(parent);
        }
    }
    skills()
        .iter()
        .filter(|skill| relevant.contains(&skill.id))
        .map(|skill| json!({"id": skill.id, "name": skill.name, "parentId": skill.parent_id}))
        .collect()
}

fn same_skill(known: &ProfileSkill, catalog_id: Option<i64>, name: &str) -> bool {
    match (known.catalog_id, catalog_id) {
        (Some(a), Some(b)) => a == b,
        _ => known.name.to_lowercase() == name.to_lowercase(),
    }
}

pub(crate) fn skill_identity(name: &str, selected: Option<i64>) -> Result<(Option<i64>, String), CoachError> {
    match matching_name(name, selected) {
        Some(entry) => Ok((Some(entry.id), entry.name.clone())),
        None if selected.is_none() => Ok((None, name.to_owned())),
        None => Err(CoachError::InvalidReply(
            "gap analysis uses a catalog ID that does not match the skill name",
        )),
    }
}

fn skill_key(catalog_id: Option<i64>, name: &str) -> String {
    match catalog_id {
        Some(id) => format!("catalog:{id}"),
        None => format!("local:{}", hex::encode(Sha256::digest(name.to_lowercase().as_bytes()))),
    }
}
