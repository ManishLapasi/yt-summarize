use std::fs::read_to_string;
use std::io::Error as IOError;
use serde_yaml::{Value, Error as YamlError};
use thiserror::Error;
use std::path::Path;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use crate::utils::enums::GameState;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("File IO error: {0}")]
    Io(#[from] IOError),
    #[error("Yaml parse error: {0}")]
    Yaml(#[from] YamlError)
}

pub fn load_from_file(filepath: &String) -> HashMap<String, Value> {
    let file_content = match read_to_string(Path::new(filepath)) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Failed to read file @ {:?} with error: {:?}", filepath, e);
            return HashMap::new();
        }
    };
    let config: HashMap<String, Value> = match serde_yaml::from_str(&file_content) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Read file @ {:?} but yaml parse error: {:?}", filepath, e);
            return HashMap::new();
        }
    };
    return config;
}

pub fn log_state_change(
    current_game_state: Res<State<GameState>>
) {
    println!("Game State changed to {:?}", current_game_state.get());
}
