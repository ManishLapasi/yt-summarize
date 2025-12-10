use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::{configs::map_config::MyMapConfig, utils::enums::Persistable};

#[derive(Resource, Serialize, Deserialize)]
pub struct MyPlayerConfig {
    pub pos: (f32, f32),
    pub maps: Vec<MyMapConfig>,
    pub current_map: usize,
    pub inventory: Vec<(String, usize)>
}

impl Persistable for MyPlayerConfig {}
