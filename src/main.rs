mod models;
mod validation;
mod commands;

use models::{GameState, Scenario};
use commands::{parse_command, LookCommand, GameCommand, CommandOutcome};
use std::io::{self, Write};
use std::fs;

fn main() {
    let yaml_content = match fs::read_to_string("story.yaml") {
        Ok(content) => content,
        Err(_) => {
            eprintln!("Erreur : Impossible de lire 'story.yaml'.");
            return;
        }
    };

    let scenario = match Scenario::from_yaml(&yaml_content) {
        Ok(scen) => scen,
        Err(e) => {
            eprintln!("Erreur de validation du scénario : {:?}", e);
            return;
        }
    };

    let mut state = GameState::new(&scenario);
    
    println!("=== DÉBUT DU JEU ===");
    let _ = LookCommand.execute(&scenario, &mut state);

    loop {
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match parse_command(&input) {
            Ok(command) => match command.execute(&scenario, &mut state) {
                Ok(CommandOutcome::Continue) => continue,
                Ok(CommandOutcome::Quit) => {
                    println!("Vous avez quitté la partie.");
                    break;
                }
                Ok(CommandOutcome::GameOver) => {
                    println!("\n*** GAME OVER ***");
                    break;
                }
                Ok(CommandOutcome::Victory(ending)) => {
                    println!("\n*** FIN ATTEINTE : {} ***", ending.to_uppercase());
                    break;
                }
                Err(e) => println!("Erreur lors de l'action : {:?}", e),
            },
            Err(e) => println!("Erreur de commande : {:?}", e),
        }
    }
}