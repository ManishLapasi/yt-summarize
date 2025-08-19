use bevy::prelude::*;
use game_common::{plugins, utils, components, configs, systems};
use utils::helpers::load_from_file;
use plugins::{window_plugin::MyWindowPlugin, character_plugin::CharacterPlugin};
use configs::sprite_config::SpriteConfig;
use systems::{player_systems, camera_systems};
use anyhow::{Result as AnyhowResult, Error as AnyhowError};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let mut app = App::new();
    let window = MyWindowPlugin::new(load_from_file(&"../../config/global.yaml".to_string()));
    let sprite_config = SpriteConfig::new(load_from_file(&"../../config/player.yaml".to_string())); 

    app
        .insert_resource(sprite_config)
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins(window)
        .add_plugins(CharacterPlugin)
        .add_systems(Startup, (
            camera_systems::setup_camera,
            player_systems::spawn_player,
        ))
        .add_systems(Update, (
            player_systems::player_input_system,
        ))
        .run();
    
    Ok(())
}
