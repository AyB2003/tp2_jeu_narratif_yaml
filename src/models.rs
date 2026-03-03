use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize, Clone)]
pub struct Scenario {
    pub start_scene: String,
    pub initial_hp: i32,
    pub scenes: Vec<Scene>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Scene {
    pub id: String,
    pub title: String,
    pub text: String,
    #[serde(default)]
    pub choices: Vec<Choice>,
    pub required_item: Option<String>,
    pub found_item: Option<String>,
    pub hp_delta: Option<i32>,
    pub ending: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Choice {
    pub label: String,
    pub next: String,
    pub required_item: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub current_scene_id: String,
    pub hp: i32,
    pub inventory: HashSet<String>,
}

impl GameState {
    pub fn new(scenario: &Scenario) -> Self {
        Self {
            current_scene_id: scenario.start_scene.clone(),
            hp: scenario.initial_hp,
            inventory: HashSet::new(),
        }
    }
}