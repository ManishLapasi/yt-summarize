use crate::configs::{controls_config::MyControlsConfig, player_config::MyPlayerConfig, sprite_config::MySpriteConfig, window_config::MyWindowConfig};
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyConfig {
    pub sprite_config: MySpriteConfig,
    pub player_config: MyPlayerConfig
}

#[derive(Resource, Serialize, Deserialize)]
pub struct MySettingsConfig {
    pub window_config: MyWindowConfig,
    pub controls_config: MyControlsConfig 
}

impl Persistable for MyConfig {}
impl Persistable for MySettingsConfig {}
