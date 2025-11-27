use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MySpriteConfig {
    pub sprite_path: String,
    pub sprite_width: f32,
    pub sprite_height: f32,
    pub animation_frame_duration: f32,
}

impl Persistable for MySpriteConfig {}
