use bevy::{input::keyboard::KeyCode, prelude::Resource};
use serde::{Deserialize, Serialize};

use crate::utils::enums::Persistable;

#[derive(Resource, Serialize, Deserialize)]
pub struct MyControlsConfig {
    pub left: KeyCode,
    pub right: KeyCode,
    pub up: KeyCode,
    pub down: KeyCode,
    pub modifier: KeyCode,
    pub enter: KeyCode,
    pub esc: KeyCode,
    pub space: KeyCode,
    pub inventory: KeyCode
}

impl Persistable for MyControlsConfig {}
