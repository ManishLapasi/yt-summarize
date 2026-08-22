use bevy::window::PresentMode;
use serde::{Deserialize, Serialize};

use crate::utils::enums::Persistable;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyWindowConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub resizable: bool,
    pub present_mode: PresentMode
}

impl Persistable for MyWindowConfig {}
