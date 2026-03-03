use crate::models::Scenario;
use std::collections::HashSet;

#[derive(Debug)]
pub enum ValidationError {
    MissingStartScene,
    DuplicateSceneId(String),
    MissingDestinationScene(String),
}

impl Scenario {
    pub fn from_yaml(content: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let scenario: Scenario = serde_yaml::from_str(content)?;
        scenario.validate()?;
        Ok(scenario)
    }


    pub fn validate(&self) -> Result<(), ValidationError> {
        let mut scene_ids = HashSet::new();

        for scene in &self.scenes {
            if !scene_ids.insert(&scene.id) {
                return Err(ValidationError::DuplicateSceneId(scene.id.clone()));
            }
        }

        if !scene_ids.contains(&self.start_scene) {
            return Err(ValidationError::MissingStartScene);
        }

        for scene in &self.scenes {
            for choice in &scene.choices {
                if !scene_ids.contains(&choice.next) {
                    return Err(ValidationError::MissingDestinationScene(choice.next.clone()));
                }
            }
        }

        Ok(())
    }


    pub fn get_scene(&self, id: &str) -> Option<&crate::models::Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }
}

use std::fmt;

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::MissingStartScene => write!(f, "Scène de départ manquante."),
            ValidationError::DuplicateSceneId(id) => write!(f, "ID de scène dupliqué: {}", id),
            ValidationError::MissingDestinationScene(id) => write!(f, "Destination introuvable: {}", id),
        }
    }
}

impl std::error::Error for ValidationError {}