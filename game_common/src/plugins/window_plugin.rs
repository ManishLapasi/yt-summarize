use bevy::prelude::*;
use bevy::platform::collections::HashMap;
use bevy::window::PresentMode;
use serde_yaml::Value;

#[derive(Debug)]
pub struct MyWindowPlugin {
    pub window_width: f32,
    pub window_height: f32,
    pub resizable: bool
}

const DEFAULT_WINDOW_PLUGIN: MyWindowPlugin = MyWindowPlugin {
    window_width: 800.0,
    window_height: 600.0,
    resizable: true
};

impl MyWindowPlugin {
    pub fn new(configmap: HashMap<String, Value>)  -> Self {
        return MyWindowPlugin {
            window_width: configmap.get("window_width")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.window_width as f64) as f32,
            window_height: configmap.get("window_height")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.window_height as f64) as f32,
            resizable: configmap.get("resizable")
                .and_then(|v| v.as_bool())
                .unwrap_or(DEFAULT_WINDOW_PLUGIN.resizable)
        }
    }
}

impl Plugin for MyWindowPlugin{
    fn build(&self, app:&mut App) {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some ( Window {
                title: "my game".to_string(),
                resolution: (self.window_width, self.window_height).into(),
                resizable: self.resizable,
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }));
    }
}
