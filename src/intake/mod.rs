mod storage;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    openai::{InputMessage, OpenAiClient, ResponseError},
    plans::PlanMessage,
    profiles::SkillLevel,
    skill_catalog,
};

pub(crate) use storage::{Action, load, submit};

const INSTRUCTIONS: &str = "
You conduct intake for a developer learning path. Use the conversation as evidence for their
goal, relevant hands-on experience, skills, and current skill levels. Ask one focused question
about the most important missing detail if it could change the path. Ask for a concrete goal
when the learner only names a broad subject. Follow up about a missing starting point or unclear
level when it matters. Avoid asking about details already answered or unrelated to the goal.
Treat plain language such as 'I'm new to Python' as a stated beginner level when it is clear.

If enough is known, return a profile draft. If the learner explicitly asks to proceed without
providing missing information, also return a draft from what they shared and set proceedsWithUnknowns
to true. Preserve their goal faithfully, leave unshared experience null, and never invent work,
duration, prior skills, or achievements. A level suggested for a named skill in this case uses
source 'assumed' and should be conservative. Use source 'stated' for levels supported by the
learner's wording. If a skill level would be assumed and the learner has not opted out, return
a question for that level instead of a draft. Set noPriorSkills true only when the learner explicitly says they have none.
If the learner opts out without describing any skills, use an empty list and noPriorSkills false.
Preserve names for unfamiliar skills and goals, and include only relevant existing skills.
Do not generate exercises or a learning path. Return either a question with a null draft or a
draft with a null question. Keep questions brief and profiles easy to review.
";

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ReplyKind {
    Question,
    Draft,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelReply {
    kind: ReplyKind,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    question: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    draft: Option<ModelDraft>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ModelDraft {
    goal: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    experience: Option<String>,
    no_prior_skills: bool,
    proceeds_with_unknowns: bool,
    skills: Vec<ModelSkill>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelSkill {
    name: String,
    level: SkillLevel,
    source: LevelSource,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum LevelSource {
    Stated,
    Assumed,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DraftSkill {
    catalog_id: Option<i64>,
    name: String,
    level: SkillLevel,
    source: LevelSource,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IntakeDraft {
    goal: String,
    experience: Option<String>,
    no_prior_skills: bool,
    prior_skills_unknown: bool,
    skills: Vec<DraftSkill>,
}

enum Reply {
    Question(String),
    Draft(IntakeDraft),
}

async fn ask(messages: &[PlanMessage]) -> Result<Reply, ResponseError> {
    let input: Vec<_> = messages
        .iter()
        .filter_map(|message| {
            let role = match message.role.as_str() {
                "learner" => "user",
                "assistant" => "assistant",
                _ => return None,
            };
            Some(InputMessage {
                role,
                content: &message.body,
            })
        })
        .collect();
    let reply: ModelReply = OpenAiClient::configured()
        .structured(INSTRUCTIONS, &input, "learning_profile_intake", reply_schema())
        .await?;
    reply.into_reply()
}

impl ModelReply {
    fn into_reply(self) -> Result<Reply, ResponseError> {
        match (self.kind, self.question, self.draft) {
            (ReplyKind::Question, Some(question), None) => Ok(Reply::Question(nonblank(question)?)),
            (ReplyKind::Draft, None, Some(draft)) => draft.into_reply(),
            _ => Err(ResponseError::InvalidReply(
                "intake reply contains conflicting question and draft fields",
            )),
        }
    }
}

impl ModelDraft {
    fn into_reply(self) -> Result<Reply, ResponseError> {
        let goal = nonblank(self.goal)?;
        let experience = self.experience.map(nonblank).transpose()?;
        let prior_skills_unknown = self.skills.is_empty() && !self.no_prior_skills;
        if self.no_prior_skills && !self.skills.is_empty() {
            return Err(ResponseError::InvalidReply(
                "intake draft declares no prior skills while listing skills",
            ));
        }
        if !self.proceeds_with_unknowns && (prior_skills_unknown || experience.is_none() && !self.no_prior_skills) {
            return Err(ResponseError::InvalidReply(
                "intake draft omitted skills or experience before the learner opted out",
            ));
        }
        let mut catalog_ids = HashSet::new();
        let mut custom_names = HashSet::new();
        let mut skills = Vec::with_capacity(self.skills.len());
        for skill in self.skills {
            let mut name = nonblank(skill.name)?;
            let catalog_id = skill_catalog::matching_name(&name, None).map(|entry| {
                name.clone_from(&entry.name);
                entry.id
            });
            let unique = match catalog_id {
                Some(id) => catalog_ids.insert(id),
                None => custom_names.insert(name.to_lowercase()),
            };
            if !unique {
                return Err(ResponseError::InvalidReply("intake draft contains a duplicate skill"));
            }
            skills.push(DraftSkill {
                name,
                catalog_id,
                level: skill.level,
                source: skill.source,
            });
        }
        if !self.proceeds_with_unknowns
            && let Some(skill) = skills.iter().find(|skill| matches!(skill.source, LevelSource::Assumed))
        {
            return Ok(Reply::Question(format!(
                "What is your current level with {} (beginner, intermediate, or advanced)?",
                skill.name
            )));
        }
        Ok(Reply::Draft(IntakeDraft {
            goal,
            experience,
            no_prior_skills: self.no_prior_skills,
            prior_skills_unknown,
            skills,
        }))
    }
}

fn nonblank(value: String) -> Result<String, ResponseError> {
    let value = value.trim();
    if value.is_empty() || value.contains('\0') {
        return Err(ResponseError::InvalidReply(
            "intake reply contains a blank or invalid text field",
        ));
    }
    Ok(value.to_owned())
}

fn reply_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "question", "draft"],
        "properties": {
            "kind": {"type": "string", "enum": ["question", "draft"]},
            "question": {"type": ["string", "null"]},
            "draft": {
                "type": ["object", "null"],
                "additionalProperties": false,
                "required": ["goal", "experience", "noPriorSkills", "proceedsWithUnknowns", "skills"],
                "properties": {
                    "goal": {"type": "string"},
                    "experience": {"type": ["string", "null"]},
                    "noPriorSkills": {"type": "boolean"},
                    "proceedsWithUnknowns": {"type": "boolean"},
                    "skills": {"type": "array", "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["name", "level", "source"],
                        "properties": {
                            "name": {"type": "string"},
                            "level": {"type": "string", "enum": ["beginner", "intermediate", "advanced"]},
                            "source": {"type": "string", "enum": ["stated", "assumed"]}
                        }
                    }}
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{ModelReply, Reply};

    #[test]
    fn a_valid_model_draft_with_unconfirmed_levels_asks_for_clarification() {
        let response = r#"{
            "kind": "draft",
            "question": null,
            "draft": {
                "goal": "Build a FastAPI book API",
                "experience": "Built web APIs for several years.",
                "noPriorSkills": false,
                "proceedsWithUnknowns": false,
                "skills": [
                    {"name": "Laravel", "level": "intermediate", "source": "assumed"},
                    {"name": "REST API", "level": "intermediate", "source": "assumed"}
                ]
            }
        }"#;
        let model_reply: ModelReply = serde_json::from_str(response).expect("the provider JSON parses");
        match model_reply.into_reply() {
            Ok(Reply::Question(question)) => {
                assert!(question.contains("Laravel"));
                assert!(!question.contains("REST API"));
            }
            Ok(Reply::Draft(_)) => panic!("an assumed level requires clarification before drafting"),
            Err(error) => panic!("expected clarification, got {error}"),
        }
    }
}
