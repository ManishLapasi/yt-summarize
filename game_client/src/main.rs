use bevy::prelude::*;
use game_common::{self, utils::enums::{GameState, MenuState}};
use game_ui;
use anyhow::{Result as AnyhowResult, Error as AnyhowError};
//use bevy_renet::netcode::{ClientAuthentication, NetcodeClientTransport};
//use std::{net::UdpSocket, time::Duration};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let window_config = game_common::plugins::window_plugin::MyWindowPlugin::new(game_common::utils::helpers::load_from_file(&"../config/global.yaml".to_string()));
    let sprite_config = game_common::configs::sprite_config::SpriteConfig::new(game_common::utils::helpers::load_from_file(&"../config/player.yaml".to_string()));
    let asset_config = game_common::plugins::asset_plugin::MyAssetPlugin::new(); 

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
        .add_systems(Startup, (
            game_common::systems::camera_systems::setup_camera,
            game_common::systems::player_systems::spawn_player,
        ))
        .add_systems(Update, (
            game_common::systems::player_systems::player_input_system.run_if(in_state(GameState::Normal)),
            game_common::systems::state_system::state_system,
            game_common::utils::helpers::log_state_change.run_if(state_changed::<GameState>),
            game_ui::systems::menu_system::menu_system.run_if(not(in_state(MenuState::Disabled))),
            game_ui::systems::menu_system::menu_action.run_if(not(in_state(MenuState::Disabled))),
        ))
        .add_systems(OnExit(MenuState::MainMenu), game_ui::systems::menu_system::despawn_menu_button)
        .run();
    
    Ok(())
}
