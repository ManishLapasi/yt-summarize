use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyPlayerConfig {
    pub pos: (f32, f32)
}

impl Persistable for MyPlayerConfig {}
