use app::plans::{create_plan, resolve_plan_id};
use app::profiles::{ProfileInput, ProfileSkill, SaveProfileOutcome, SkillLevel, load_profile, save_profile};
use laravel::testing::prelude::*;

async fn plan_id(goal: &str) -> laravel::Result<i64> {
    let token = create_plan(goal).await?;
    Ok(resolve_plan_id(&token).await?.expect("issued plan"))
}

fn skill(name: &str, catalog_id: Option<i64>, level: SkillLevel) -> ProfileSkill {
    ProfileSkill {
        catalog_id,
        name: name.into(),
        level,
    }
}

fn api_profile() -> ProfileInput {
    ProfileInput {
        goal: "Build a FastAPI API.\n  Start with a book endpoint.".into(),
        experience: Some("Three years building APIs.".into()),
        skills: vec![
            skill("REST API", Some(377), SkillLevel::Intermediate),
            skill("Laravel", Some(4), SkillLevel::Intermediate),
        ],
    }
}

#[laravel::test]
async fn profiles_round_trip_ordered_skills_and_keep_plans_independent(_app: Application) -> laravel::Result<()> {
    let api = plan_id("Build an API").await?;
    let cli = plan_id("Build a CLI").await?;
    assert!(load_profile(api).await?.is_none());

    let SaveProfileOutcome::Saved(original) = save_profile(api, None, api_profile()).await? else {
        panic!("expected a newly confirmed profile");
    };
    assert_eq!(original.version, 1);
    assert_eq!(original.profile, api_profile());
    assert_eq!(load_profile(api).await?, Some(original));

    let cli_profile = ProfileInput {
        goal: "Build a Gleam CLI".into(),
        experience: None,
        skills: vec![
            skill("SQL", Some(92), SkillLevel::Intermediate),
            skill("Gleam", None, SkillLevel::Beginner),
        ],
    };
    let SaveProfileOutcome::Saved(saved_cli) = save_profile(cli, None, cli_profile).await? else {
        panic!("expected a confirmed CLI profile");
    };

    let mut edit = api_profile();
    edit.skills.clear();
    edit.experience = None;
    let SaveProfileOutcome::Saved(edited) = save_profile(api, Some(1), edit).await? else {
        panic!("expected a saved edit");
    };
    assert_eq!(edited.version, 2);
    assert!(edited.profile.skills.is_empty());
    assert!(edited.profile.experience.is_none());
    assert_eq!(load_profile(api).await?, Some(edited));
    assert_eq!(load_profile(cli).await?, Some(saved_cli));
    Ok(())
}

#[laravel::test]
async fn conflicting_and_failed_saves_preserve_the_previous_snapshot(_app: Application) -> laravel::Result<()> {
    let fresh = plan_id("Fresh plan").await?;
    let mut invalid = api_profile();
    invalid.skills[1].name = "Invalid\0skill".into();
    assert!(save_profile(fresh, None, invalid).await.is_err());
    assert!(load_profile(fresh).await?.is_none());

    let api = plan_id("Build an API").await?;
    save_profile(api, None, api_profile()).await?;
    let mut edit = api_profile();
    edit.skills[0].level = SkillLevel::Advanced;
    save_profile(api, Some(1), edit).await?;
    let saved = load_profile(api).await?;
    assert_eq!(saved.as_ref().unwrap().version, 2);

    for expected in [None, Some(1)] {
        assert_eq!(
            save_profile(api, expected, api_profile()).await?,
            SaveProfileOutcome::Conflict
        );
        assert_eq!(load_profile(api).await?, saved);
    }

    let mut invalid = api_profile();
    invalid.skills[1].name = "Invalid\0skill".into();
    assert!(save_profile(api, Some(2), invalid).await.is_err());
    assert_eq!(load_profile(api).await?, saved);
    Ok(())
}
