use crate::models::{GameState, Scenario};

#[derive(Debug, PartialEq)]
pub enum CommandOutcome {
    Continue,
    Quit,
    GameOver,
    Victory(String),
}

#[derive(Debug, PartialEq)]
pub enum GameError {
    InvalidChoice,
    MissingItem(String),
}


pub trait GameCommand {
    fn execute(&self, scenario: &Scenario, state: &mut GameState) -> Result<CommandOutcome, GameError>;
}


pub struct LookCommand;
pub struct ChooseCommand(pub usize);
pub struct InventoryCommand;
pub struct StatusCommand;
pub struct QuitCommand;



#[derive(Debug)]
pub enum ParseError {
    UnknownCommand,
    MissingArgument,
    InvalidArgument,
}


pub fn parse_command(line: &str) -> Result<Box<dyn GameCommand>, ParseError> {
    let parts: Vec<&str> = line.trim().split_whitespace().collect();
    if parts.is_empty() {
        return Err(ParseError::UnknownCommand);
    }

    match parts[0].to_lowercase().as_str() {

        "look" => Ok(Box::new(LookCommand)),
        "inventory" => Ok(Box::new(InventoryCommand)),
        "status" => Ok(Box::new(StatusCommand)),
        "quit" => Ok(Box::new(QuitCommand)),
        "choose" => {
            if parts.len() < 2 {
                Err(ParseError::MissingArgument)
            } else if let Ok(idx) = parts[1].parse::<usize>() {
                Ok(Box::new(ChooseCommand(idx)))
            } else {
                Err(ParseError::InvalidArgument)
            }
        }
        _ => Err(ParseError::UnknownCommand),
    }
}

impl GameCommand for LookCommand {
    fn execute(&self, scenario: &Scenario, state: &mut GameState) -> Result<CommandOutcome, GameError> {
        if let Some(scene) = scenario.get_scene(&state.current_scene_id) {
            println!("\n--- {} ---", scene.title);
            println!("{}", scene.text);
            if !scene.choices.is_empty() {
                println!("\nChoix possibles :");
                for (i, choice) in scene.choices.iter().enumerate() {
                    let req = match &choice.required_item {
                        Some(item) => format!(" (Nécessite: {})", item),
                        None => String::new(),
                    };
                    println!("  {}. {}{}", i + 1, choice.label, req);
                }
            }
        }
        Ok(CommandOutcome::Continue)
    }
}

impl GameCommand for ChooseCommand {
    fn execute(&self, scenario: &Scenario, state: &mut GameState) -> Result<CommandOutcome, GameError> {
        let scene = scenario.get_scene(&state.current_scene_id).unwrap();
        
        if self.0 == 0 || self.0 > scene.choices.len() {
            return Err(GameError::InvalidChoice);
        }
        let choice = &scene.choices[self.0 - 1];

        if let Some(req) = &choice.required_item {
            if !state.inventory.contains(req) {
                return Err(GameError::MissingItem(req.clone()));
            }
        }

        state.current_scene_id = choice.next.clone();
        let new_scene = scenario.get_scene(&state.current_scene_id).unwrap();

        if let Some(item) = &new_scene.found_item {
            state.inventory.insert(item.clone());
            println!(">> Vous avez trouvé un objet : {} !", item);
        }

        if let Some(delta) = new_scene.hp_delta {
            state.hp += delta;
            println!(">> HP modifiés : {} (HP actuels : {})", delta, state.hp);
        }

        if state.hp <= 0 {
            return Ok(CommandOutcome::GameOver);
        }

        if let Some(ending) = &new_scene.ending {
            if ending == "victory" || ending == "escape" {
                 return Ok(CommandOutcome::Victory(ending.clone()));
            } else {
                 return Ok(CommandOutcome::GameOver);
            }
        }

        LookCommand.execute(scenario, state)
    }
}

impl GameCommand for InventoryCommand {
    fn execute(&self, _scenario: &Scenario, state: &mut GameState) -> Result<CommandOutcome, GameError> {
        println!("Inventaire : {:?}", state.inventory);
        Ok(CommandOutcome::Continue)
    }
}

impl GameCommand for StatusCommand {
    fn execute(&self, _scenario: &Scenario, state: &mut GameState) -> Result<CommandOutcome, GameError> {
        println!("HP: {} | Scène actuelle: {}", state.hp, state.current_scene_id);
        Ok(CommandOutcome::Continue)
    }
}

impl GameCommand for QuitCommand {
    fn execute(&self, _scenario: &Scenario, _state: &mut GameState) -> Result<CommandOutcome, GameError> {
        Ok(CommandOutcome::Quit)
    }
}