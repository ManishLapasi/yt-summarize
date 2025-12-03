use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyMapConfig {
    pub idx: u32,
}

impl Persistable for MyMapConfig {}
