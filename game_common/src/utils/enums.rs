use std::{path::Path, process};

use bevy::prelude::*;
use serde::{de::DeserializeOwned, Serialize};

#[derive(Resource)]
pub struct FileSystems {
    pub config_dir: String,
    pub assets_dir: String
}

impl Default for FileSystems {
    fn default() -> Self {
        FileSystems { config_dir: String::from("../configs"), assets_dir: String::from("../assets") }
    }
}

impl FileSystems {
    pub fn new(config_dir: String, assets_dir: String) -> Self {
        FileSystems { config_dir: config_dir, assets_dir: assets_dir }
    }
}

#[derive(States, Hash, Eq, PartialEq, Clone, Debug, Default)]
pub enum GameState {
    #[default]
    Normal, 
    StartupMenu,
    Loading,
    Paused,
    MainMenu,
    Teleporting
}
#[derive(Debug)]
pub enum CharacterDirection {
    Up,
    Down,
    Left,
    Right
}

pub trait Persistable: Serialize + DeserializeOwned {
    fn save(&self, file_path: &Path) {
        match serde_yaml::to_string(&self) {
            Ok(yaml_string) => {
                info!("Serialized to yaml string, saving...");
                match std::fs::write(file_path, yaml_string) {
                    Ok(_) => {info!("Saved successfully!")},
                    Err(e) => {info!("Error while saving to {} {}", file_path.display(), e)}
                }
            }
            Err(e) => {
                info!("Error while serializing to yaml string - {e}");
            }
        }
    }

    fn load(file_path: &Path) -> Self {
        match std::fs::read_to_string(file_path) {
            Ok(yaml_string) => {
                info!("Deserialized from yaml file, loading...");
                match serde_yaml::from_str(&yaml_string) {
                    Ok(persistable_object) => persistable_object,
                    Err(e) => {
                        info!("Error while loading resource {}", e);
                        process::exit(1);
                    }
                }
            }
            Err(e) => {
                info!("Error while deserializing - {}", e);
                process::exit(1);
            }
        }
    }

}
