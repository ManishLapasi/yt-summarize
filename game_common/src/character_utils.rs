use std::collections::HashMap;
use serde_yaml::Value;
use std::sync::LazyLock;

pub static SANE_DEFAULTS: LazyLock<HashMap<String, Value>> = LazyLock::new(|| {
    HashMap::from([
        ("sprite_sheet".to_string(), Value::from("/assets/Pipoya/Male/Male 03-1.png")),
        ("x".to_string(), Value::from(100.0)),
        ("y".to_string(), Value::from(100.0)),
        ("speed".to_string(), Value::from(200.0)),
        ("size".to_string(), Value::from(32.0)),
        ("movable".to_string(), Value::from(false)),
        ("sprite_frame_x".to_string(), Value::from(1.0)),
        ("sprite_frame_y".to_string(), Value::from(0.0)),
        ("sprite_width".to_string(), Value::from(32.0)),
        ("sprite_height".to_string(), Value::from(32.0)),
        ("animation_timer".to_string(), Value::from(0.0)),
        ("frame_duration".to_string(), Value::from(0.15)),
        ("is_moving".to_string(), Value::from(false))
    ])
});

pub fn load_from_config_or_defaults(mut config: HashMap<String, Value>) -> HashMap<String, Value> {
    for (key,value) in SANE_DEFAULTS.iter() {
        if !config.contains_key(key) {
            config.insert(key.clone(), value.clone());
        }
    }
    return config;
} 
