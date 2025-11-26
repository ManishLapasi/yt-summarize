use bevy::prelude::*;
use game_common::{self, utils::enums::{GameState, MenuState}};
use game_ui::{self, configs::{directional_navigation_config, input_dispatch_config}};
use anyhow::{Result as AnyhowResult, Error as AnyhowError};
//use bevy_renet::netcode::{ClientAuthentication, NetcodeClientTransport};
//use std::{net::UdpSocket, time::Duration};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let window_config = game_common::configs::window_config::MyWindowConfig::new(game_common::utils::helpers::load_from_file(&"../config/global.yaml".to_string()));
    let sprite_config = game_common::configs::sprite_config::SpriteConfig::new(game_common::utils::helpers::load_from_file(&"../config/player.yaml".to_string()));
    let asset_config = game_common::configs::asset_config::MyAssetConfig::new(); 
    let input_dispatch_config = game_ui::configs::input_dispatch_config::MyInputDispatchConfig::new();
    let directional_navigation_config= game_ui::configs::directional_navigation_config::MyDirectionalNavigationConfig::new();

    App::new()
        .add_plugins(
            game_common::plugins::default_plugin::MyDefaultPlugin::new(window_config, asset_config)
        )
        .init_state::<game_common::utils::enums::GameState>()
        .init_state::<game_common::utils::enums::MenuState>()
        .insert_resource(sprite_config)
        .insert_resource(ClearColor(Color::BLACK))
        //.insert_resource(renet_client_transport())
        .add_plugins(game_common::plugins::character_plugin::CharacterPlugin)
        .add_plugins(game_ui::plugins::ui_plugin::MyUIPlugin::new(input_dispatch_config, directional_navigation_config))
        .add_systems(Startup, (
            game_common::systems::camera_systems::setup_camera,
            game_common::systems::player_systems::spawn_player,
        ))
        .add_systems(Update, (
            game_common::systems::player_systems::player_input_system.run_if(in_state(GameState::Normal)),
            game_common::systems::state_system::state_system,
            game_common::utils::helpers::log_state_change.run_if(state_changed::<GameState>),
        ))
        .run();
    
    Ok(())
}
