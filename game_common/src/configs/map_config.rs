use std::collections::HashMap;

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyMapConfig {
    pub idx: usize,
}

pub const IDX_TO_MAPS: &[&'static str] = &[
    "map6.tmx",
];

impl Persistable for MyMapConfig {}
