use std::collections::{BTreeMap, HashSet};

use laravel::http::{HeaderMap, Json, StatusCode};
use serde_json::{Value, json};

use super::plans::{PlanResponse, current_plan_id, storage_error};
use crate::profiles::{ProfileInput, ProfileSkill, SaveProfileOutcome, SkillLevel, save_profile_with_prior_skills};
use crate::skill_catalog;

type FieldErrors = BTreeMap<String, &'static str>;

pub async fn save(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let (expected_version, profile, prior_skills_unknown) = match validate(&input) {
        Ok(input) => input,
        Err(errors) => return (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "errors": errors }))),
    };
    match save_profile_with_prior_skills(plan_id, expected_version, profile, prior_skills_unknown).await {
        Ok(SaveProfileOutcome::Saved(profile)) => (StatusCode::OK, Json(json!({ "profile": profile }))),
        Ok(SaveProfileOutcome::Conflict) => (
            StatusCode::CONFLICT,
            Json(json!({ "message": "This profile changed. Load the latest profile before saving." })),
        ),
        Err(_) => storage_error(),
    }
}

fn validate(input: &Value) -> Result<(Option<i32>, ProfileInput, bool), FieldErrors> {
    let mut errors = FieldErrors::new();
    let expected_version = match input.get("expectedVersion") {
        Some(Value::Null) => None,
        field => {
            let version = field
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .filter(|version| *version > 0);
            if version.is_none() {
                errors.insert("expectedVersion".into(), "Use a valid profile version.");
            }
            version
        }
    };

    let goal = text(input.get("goal")).filter(|goal| !goal.is_empty());
    if goal.is_none() {
        errors.insert("goal".into(), "Enter a goal for this plan.");
    }
    let experience = match input.get("experience") {
        None | Some(Value::Null) => None,
        value => match text(value) {
            Some(value) => Some(value).filter(|value| !value.is_empty()),
            None => {
                errors.insert("experience".into(), "Enter experience as text.");
                None
            }
        },
    };
    let no_prior_skills = input.get("noPriorSkills").and_then(Value::as_bool);
    if no_prior_skills.is_none() {
        errors.insert("noPriorSkills".into(), "Choose whether you have prior skills.");
    }
    let prior_skills_unknown = match input.get("priorSkillsUnknown") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => {
            errors.insert(
                "priorSkillsUnknown".into(),
                "Choose whether your prior skills are unknown.",
            );
            false
        }
    };

    let mut skills = Vec::new();
    if let Some(rows) = input.get("skills").and_then(Value::as_array) {
        match (no_prior_skills, prior_skills_unknown, rows.is_empty()) {
            (Some(false), false, true) => {
                errors.insert("skills".into(), "Add a skill or select No prior skills.");
            }
            (Some(true), _, false) => {
                errors.insert("skills".into(), "Remove the skills or clear No prior skills.");
            }
            (Some(true), true, true) | (Some(false), true, false) => {
                errors.insert(
                    "priorSkillsUnknown".into(),
                    "Choose unknown only when no skills are listed and No prior skills is clear.",
                );
            }
            _ => {}
        }

        let mut catalog_ids = HashSet::new();
        let mut custom_names = HashSet::new();
        for (index, row) in rows.iter().enumerate() {
            let Some(skill) = validate_skill(row, index, &mut errors) else {
                continue;
            };
            let unique = match skill.catalog_id {
                Some(id) => catalog_ids.insert(id),
                None => custom_names.insert(skill.name.to_lowercase()),
            };
            if !unique {
                errors.insert(format!("skills.{index}.name"), "This skill is already listed.");
            }
            skills.push(skill);
        }
    } else {
        errors.insert("skills".into(), "Enter a list of skills.");
    }

    match goal {
        Some(goal) if errors.is_empty() => Ok((
            expected_version,
            ProfileInput {
                goal: goal.to_owned(),
                experience: experience.map(str::to_owned),
                skills,
            },
            prior_skills_unknown,
        )),
        _ => Err(errors),
    }
}

fn validate_skill(row: &Value, index: usize, errors: &mut FieldErrors) -> Option<ProfileSkill> {
    let name = text(row.get("name")).filter(|name| !name.is_empty());
    if name.is_none() {
        errors.insert(format!("skills.{index}.name"), "Enter a skill name.");
    }
    let level = row.get("level").and_then(Value::as_str).and_then(SkillLevel::parse);
    if level.is_none() {
        errors.insert(format!("skills.{index}.level"), "Choose a skill level.");
    }

    let selected = row.get("catalogId").filter(|value| !value.is_null());
    let name = name?;
    let catalog = match selected {
        Some(value) => {
            let entry = value
                .as_i64()
                .and_then(|id| skill_catalog::matching_name(name, Some(id)));
            if entry.is_none() {
                errors.insert(
                    format!("skills.{index}.catalogId"),
                    "Choose a matching catalog skill or edit the name.",
                );
            }
            Some(entry?)
        }
        None => skill_catalog::matching_name(name, None),
    };

    Some(ProfileSkill {
        catalog_id: catalog.map(|skill| skill.id),
        name: catalog.map_or(name, |skill| skill.name.as_str()).to_owned(),
        level: level?,
    })
}

fn text(value: Option<&Value>) -> Option<&str> {
    value?.as_str().map(str::trim).filter(|value| !value.contains('\0'))
}
