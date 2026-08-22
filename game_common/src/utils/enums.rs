use std::{default, path::Path, process};
use bevy::prelude::*;
use serde::{de::DeserializeOwned, Serialize};

#[derive(Resource)]
pub struct FileSystems {
    pub config_dir: String,
    pub assets_dir: String,
    pub base_save: String,
    pub base_settings: String
}

impl Default for FileSystems {
    fn default() -> Self {
        FileSystems { config_dir: String::from("../configs"), assets_dir: String::from("../assets"), base_save: String::from("new_save.yaml"), base_settings: String::from("settings_data.yaml") }
    }
}

impl FileSystems {
    pub fn new(config_dir: String, assets_dir: String, base_save: String, base_settings: String) -> Self {
        FileSystems { config_dir: config_dir, assets_dir: assets_dir, base_save: base_save, base_settings: base_settings }
    }
}

#[derive(States, Hash, Eq, PartialEq, Clone, Debug, Default)]
pub enum GameState {
    #[default]
    Startup,
    Menu,
    Normal, 
    Paused,
    Teleporting
}

#[derive(Debug)]
pub enum CharacterDirection {
    Up,
    Down,
    Left,
    Right
}

#[derive(States, Hash, Eq, PartialEq, Clone, Debug, Default)]
pub enum InventoryDisplay {
    #[default]
    Hidden,
    Visible 
}
#[derive(Component, Debug, Clone, Copy)]
pub enum MenuType {
    Normal,
    LoadMenu,
    MainMenu,
    StartupMenu,
}

#[derive(Resource)]
pub struct MenuStack {
    pub menu_stack: Vec<(MenuType,Vec<Entity>)>
}

impl Default for MenuStack {
    fn default() -> Self {
        return MenuStack { menu_stack: vec![] };
    }
}

#[derive(Debug, Clone, Message)]
pub struct MenuPushEvent(pub MenuType);

#[derive(Debug, Clone, Message)]
pub struct MenuPopEvent();

#[derive(Debug, Clone, Message)]
pub struct MenuPopAllEvent();

pub trait Persistable: Serialize + DeserializeOwned {
    fn save(&self, file_path: &Path) {
        info!("[{}] - Saving", std::any::type_name::<Self>());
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
        info!("[{}] - Loading", std::any::type_name::<Self>());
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
