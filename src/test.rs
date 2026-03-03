#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Scenario, Scene, Choice, GameState};
    use crate::validation::ValidationError;

    fn get_mock_scenario() -> Scenario {
        Scenario {
            start_scene: "start".to_string(),
            initial_hp: 10,
            scenes: vec![
                Scene {
                    id: "start".to_string(),
                    title: "Début".to_string(),
                    text: "".to_string(),
                    choices: vec![
                        Choice { label: "Aller".to_string(), next: "end".to_string(), required_item: None },
                        Choice { label: "Porte fermée".to_string(), next: "secret".to_string(), required_item: Some("clef".to_string()) },
                        Choice { label: "Poison".to_string(), next: "trap".to_string(), required_item: None }
                    ],
                    required_item: None,
                    found_item: None,
                    hp_delta: None,
                    ending: None,
                },
                Scene {
                    id: "end".to_string(),
                    title: "Fin".to_string(),
                    text: "".to_string(),
                    choices: vec![],
                    required_item: None,
                    found_item: None,
                    hp_delta: None,
                    ending: Some("victory".to_string()),
                },
                Scene {
                    id: "trap".to_string(),
                    title: "Piège".to_string(),
                    text: "".to_string(),
                    choices: vec![],
                    required_item: None,
                    found_item: None,
                    hp_delta: Some(-20),
                    ending: None,
                },
                Scene {
                    id: "secret".to_string(),
                    title: "Secret".to_string(),
                    text: "".to_string(),
                    choices: vec![],
                    required_item: None,
                    found_item: None,
                    hp_delta: None,
                    ending: None,
                }
            ],
        }
    }

    #[test]
    fn test_nominal_path_to_victory() {
        let scenario = get_mock_scenario();
        let mut state = GameState::new(&scenario);
        let cmd = ChooseCommand(1);
        let result = cmd.execute(&scenario, &mut state);
        assert_eq!(result.unwrap(), CommandOutcome::Victory("victory".to_string()));
    }

    #[test]
    fn test_invalid_choice() {
        let scenario = get_mock_scenario();
        let mut state = GameState::new(&scenario);
        let cmd = ChooseCommand(99); 
        let result = cmd.execute(&scenario, &mut state);
        assert_eq!(result.unwrap_err(), GameError::InvalidChoice);
    }

    #[test]
    fn test_conditional_choice_without_item() {
        let scenario = get_mock_scenario();
        let mut state = GameState::new(&scenario);
        let cmd = ChooseCommand(2);
        let result = cmd.execute(&scenario, &mut state);
        assert_eq!(result.unwrap_err(), GameError::MissingItem("clef".to_string()));
    }

    #[test]
    fn test_game_over_hp_loss() {
        let scenario = get_mock_scenario();
        let mut state = GameState::new(&scenario);
        let cmd = ChooseCommand(3);
        let result = cmd.execute(&scenario, &mut state);
        assert_eq!(result.unwrap(), CommandOutcome::GameOver);
    }

    #[test]
    fn test_invalid_yaml_scenario() {
        let invalid_yaml = "
start_scene: unknown
initial_hp: 10
scenes:
  - id: start
    title: Start
    text: ''
        ";
        let result = Scenario::from_yaml(invalid_yaml);
        assert!(result.is_err());
    }
}