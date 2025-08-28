use bevy::prelude::Resource;
use bevy::platform::collections::HashMap;
use serde_yaml::Value;

#[derive(Resource)]
pub struct SpriteConfig {
    pub sprite_path: String,
    pub sprite_width: f32,
    pub sprite_height: f32,
    pub animation_frame_duration: f32,
}

impl Default for SpriteConfig {
    fn default() -> Self {
        return SpriteConfig {
            sprite_path: "Male.png".to_string(),
            sprite_width: 32.0,
            sprite_height: 32.0,
            animation_frame_duration: 0.15
        };
    }
}

impl SpriteConfig {
    pub fn new(configmap: HashMap<String, Value>)  -> Self {
        let default_config = SpriteConfig::default();
        return SpriteConfig {
            sprite_path: configmap.get("sprite_path")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or(default_config.sprite_path),
            sprite_width: configmap.get("sprite_width")
                .and_then(|v| v.as_f64())
                .unwrap_or(default_config.sprite_width as f64) as f32,
            sprite_height: configmap.get("sprite_height")
                .and_then(|v| v.as_f64())
                .unwrap_or(default_config.sprite_height as f64) as f32,
            animation_frame_duration: configmap.get("animation_frame_duration")
                .and_then(|v| v.as_f64())
                .unwrap_or(default_config.animation_frame_duration as f64) as f32
        }
    }
}
