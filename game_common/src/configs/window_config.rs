use bevy::prelude::*;
use bevy::platform::collections::HashMap;
use bevy::window::PresentMode;
use serde_yaml::Value;

#[derive(Debug)]
pub struct MyWindowConfig {
    pub window_width: f32,
    pub window_height: f32,
    pub resizable: bool,
    pub present_mode: PresentMode
}

pub const DEFAULT_WINDOW_PLUGIN: MyWindowConfig = MyWindowConfig {
    window_width: 800.0,
    window_height: 600.0,
    resizable: true,
    present_mode: PresentMode::AutoVsync
};

impl MyWindowConfig {
    pub fn new(configmap: HashMap<String, Value>)  -> Self {
        return MyWindowConfig {
            window_width: configmap.get("window_width")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.window_width as f64) as f32,
            window_height: configmap.get("window_height")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.window_height as f64) as f32,
            resizable: configmap.get("resizable")
                .and_then(|v| v.as_bool())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.resizable),
            present_mode: DEFAULT_WINDOW_PLUGIN.present_mode
        }
    }
}
