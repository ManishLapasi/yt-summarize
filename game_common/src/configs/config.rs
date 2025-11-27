use crate::configs::{player_config::MyPlayerConfig, sprite_config::MySpriteConfig, window_config::MyWindowConfig};
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyConfig {
    pub window_config: MyWindowConfig,
    pub sprite_config: MySpriteConfig,
    pub player_config: MyPlayerConfig
}

impl Persistable for MyConfig {}
