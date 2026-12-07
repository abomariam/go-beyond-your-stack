use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub(crate) struct CatalogSkill {
    pub id: i64,
    pub name: String,
    #[serde(default, skip_serializing)]
    pub parent_id: Option<i64>,
}

static SKILLS: LazyLock<Vec<CatalogSkill>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../skills.json")).expect("checked-in skill catalog must contain IDs and names")
});

pub(crate) fn skills() -> &'static [CatalogSkill] {
    &SKILLS
}

pub(crate) fn matching_name(name: &str, selected: Option<i64>) -> Option<&'static CatalogSkill> {
    let name = name.to_lowercase();
    let mut matches = skills()
        .iter()
        .filter(|skill| selected.is_none_or(|id| skill.id == id) && skill.name.to_lowercase() == name);
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}
