use std::collections::HashMap;

use bevy::ecs::resource::Resource;

pub struct GameItem {
    pub name: String,
    pub description: String
}

#[derive(Resource)]
pub struct ItemRegistry {
    pub items: HashMap<String, GameItem>
}

impl ItemRegistry {
    pub fn new() -> Self {
        return ItemRegistry {
            items: vec![
                ("potion", "A potion"),
                ("elixir", "An elixir"),
            ].into_iter().map(|tuple| {
                (tuple.0.to_string(), GameItem {
                    name: tuple.0.to_string(),
                    description: tuple.1.to_string()
                })
            })
            .collect()
        }
    }
}
