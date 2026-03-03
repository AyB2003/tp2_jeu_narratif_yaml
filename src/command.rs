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