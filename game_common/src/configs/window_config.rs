use bevy::window::PresentMode;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use crate::utils::enums::Persistable;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyWindowConfig {
    pub window_width: f32,
    pub window_height: f32,
    pub resizable: bool,
    pub present_mode: PresentMode
}

impl Persistable for MyWindowConfig {}
