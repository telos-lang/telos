// Shared language-neutral corpus reader for semantic and runtime tests.
// The independent generator lives in the Stable Tuples planning workspace.
use serde::Deserialize;

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Shape {
    #[serde(default)]
    pub p: Vec<String>,
    #[serde(default)]
    pub l: Vec<(String, String)>,
    pub pt: Option<String>,
    pub lt: Option<String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Corpus {
    pub shapes: Vec<Shape>,
    pub values: Vec<Vec<(Option<String>, String)>>,
    pub relations: Vec<(String, usize, usize, bool)>,
    pub memberships: Vec<(usize, usize, bool)>,
}

pub fn load() -> Corpus {
    serde_json::from_str(include_str!("../fixtures/tuples/relations.json")).expect("checked-in independent G1 corpus")
}

/// Fixture spelling uses # to denote a Symbol literal, not a payload byte.
/// Treat the rest as opaque canonical identity; this is not a selector encoder test.
pub fn label(text: &str) -> &str {
    text.strip_prefix('#').expect("canonical Symbol fixture label")
}
