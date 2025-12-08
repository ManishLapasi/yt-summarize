use std::{fs::File, io::BufReader};
use std::io::Error as IOError;
use std::process;
use serde_yaml::Error as YamlError;
use thiserror::Error;
use bevy::prelude::*;
use crate::utils::enums::{GameState, MenuState};

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("File IO error: {0}")]
    Io(#[from] IOError),
    #[error("Yaml parse error: {0}")]
    Yaml(#[from] YamlError)
}

pub fn load_from_file(filepath: &String) -> serde_yaml::Value {
    match File::open(filepath) {
        Ok(_file) => {
            match serde_yaml::from_reader(BufReader::new(_file)) {
                Ok(_yaml_reader) => {
                    return _yaml_reader;
                }
                Err(e) => {
                    info!("File exists but possibly corrupted! Error - {}", e);
                    process::exit(1);
                }
            } 
        }
        Err(e) => {
            info!("Error while opening file {filepath} - {e}");
            process::exit(1);
        }
    };
}

pub fn log_state_change(
    current_game_state: Res<State<GameState>>,
    current_menu_state: Res<State<MenuState>>
) {
    info!("Game State changed to {:?}", current_game_state.get());
    info!("Menu State changed to {:?}", current_menu_state.get());
}
