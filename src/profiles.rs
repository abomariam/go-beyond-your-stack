use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SkillLevel {
    Beginner,
    Intermediate,
    Advanced,
}

impl SkillLevel {
    pub(crate) fn parse(level: &str) -> Option<Self> {
        match level {
            "beginner" => Some(Self::Beginner),
            "intermediate" => Some(Self::Intermediate),
            "advanced" => Some(Self::Advanced),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Beginner => "beginner",
            Self::Intermediate => "intermediate",
            Self::Advanced => "advanced",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSkill {
    pub catalog_id: Option<i64>,
    pub name: String,
    pub level: SkillLevel,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProfileInput {
    pub goal: String,
    pub experience: Option<String>,
    pub skills: Vec<ProfileSkill>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedProfile {
    pub version: i32,
    no_prior_skills: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) prior_skills_unknown: bool,
    #[serde(flatten)]
    pub profile: ProfileInput,
}

impl SavedProfile {
    pub(crate) fn new(version: i32, profile: ProfileInput, prior_skills_unknown: bool) -> Self {
        Self {
            version,
            no_prior_skills: profile.skills.is_empty() && !prior_skills_unknown,
            prior_skills_unknown,
            profile,
        }
    }
}

#[derive(db::FromRow)]
struct ProfileRow {
    goal: String,
    experience: Option<String>,
    version: i32,
    prior_skills_unknown: bool,
    catalog_id: Option<i64>,
    name: Option<String>,
    level: Option<String>,
}

pub(crate) async fn load_profile(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<Option<SavedProfile>> {
    let rows = db::query!(
        tx,
        "SELECT p.goal, p.experience, p.version, p.prior_skills_unknown, s.catalog_id, s.name, s.level
         FROM plan_profiles AS p
         LEFT JOIN plan_profile_skills AS s ON s.plan_id = p.plan_id
         WHERE p.plan_id = {plan_id}
         ORDER BY s.position ASC"
    )
    .select_as::<ProfileRow>()
    .await?;
    let Some(first) = rows.first() else {
        return Ok(None);
    };
    let version = first.version;
    let prior_skills_unknown = first.prior_skills_unknown;
    let goal = first.goal.clone();
    let experience = first.experience.clone();
    let mut skills = Vec::with_capacity(rows.len());

    for row in rows {
        if let Some(name) = row.name {
            let level = row
                .level
                .as_deref()
                .and_then(SkillLevel::parse)
                .ok_or_else(|| Error::msg("Stored profile skill has an invalid level"))?;
            skills.push(ProfileSkill {
                catalog_id: row.catalog_id,
                name,
                level,
            });
        }
    }

    Ok(Some(SavedProfile::new(
        version,
        ProfileInput {
            goal,
            experience,
            skills,
        },
        prior_skills_unknown,
    )))
}

pub(crate) async fn write_profile(
    tx: &mut AnyTransaction<'_>,
    plan_id: i64,
    expected_version: Option<i32>,
    input: &ProfileInput,
    prior_skills_unknown: bool,
) -> laravel::Result<Option<i32>> {
    let goal = input.goal.as_str();
    let experience = input.experience.as_deref();
    let version = match expected_version {
        Some(expected) => {
            db::query!(
                tx,
                "UPDATE plan_profiles
                     SET goal = {goal}, experience = {experience}, version = version + 1,
                         prior_skills_unknown = {prior_skills_unknown}
                     WHERE plan_id = {plan_id} AND version = {expected}
                     RETURNING version"
            )
            .scalar::<i32>()
            .await?
        }
        None => {
            db::query!(
                tx,
                "INSERT INTO plan_profiles (plan_id, goal, experience, version, prior_skills_unknown)
                     VALUES ({plan_id}, {goal}, {experience}, 1, {prior_skills_unknown})
                     ON CONFLICT (plan_id) DO NOTHING
                     RETURNING version"
            )
            .scalar::<i32>()
            .await?
        }
    };
    let Some(version) = version else {
        return Ok(None);
    };

    if expected_version.is_some() {
        db::query!(tx, "DELETE FROM plan_profile_skills WHERE plan_id = {plan_id}")
            .delete()
            .await?;
    }
    for (index, skill) in input.skills.iter().enumerate() {
        let position = i32::try_from(index).map_err(|_| Error::msg("Too many profile skills"))?;
        let catalog_id = skill.catalog_id;
        let name = skill.name.as_str();
        let level = skill.level.as_str();
        db::query!(
            tx,
            "INSERT INTO plan_profile_skills (plan_id, position, catalog_id, name, level)
                 VALUES ({plan_id}, {position}, {catalog_id}, {name}, {level})"
        )
        .insert()
        .await?;
    }

    Ok(Some(version))
}
