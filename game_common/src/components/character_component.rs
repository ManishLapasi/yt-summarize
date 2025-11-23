use bevy::prelude::*;
use serde_yaml::Value;
use bevy::platform::collections::HashMap;

#[derive(Component, Debug)]
pub struct Character {
    pub movable: bool,
    pub speed: f32,
    pub size: f32,
}

const DEFAULT_CHARACTER: Character = Character {
    movable: false,
    speed: 200.0,
    size: 32.0,
};

impl Character {
    pub fn new(configmap: HashMap<String, Value>) -> Self {
        return Character {
            movable: configmap.get("movable")
                .and_then(|v| v.as_bool())
                .unwrap_or(DEFAULT_CHARACTER.movable),
            speed: configmap.get("speed")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_CHARACTER.speed as f64) as f32,
            size: configmap.get("size")
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_CHARACTER.size as f64) as f32,
        }
    }
} 
