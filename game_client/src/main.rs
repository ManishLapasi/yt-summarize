use bevy::prelude::*;
use game_common::{plugins, utils, configs, systems};
use utils::helpers::load_from_file;
use plugins::{window_plugin::MyWindowPlugin, character_plugin::CharacterPlugin};
use configs::sprite_config::SpriteConfig;
use systems::{player_systems, camera_systems};
use anyhow::{Result as AnyhowResult, Error as AnyhowError};
use bevy_renet::netcode::{ClientAuthentication, NetcodeClientTransport};
use std::{net::UdpSocket, time::Duration};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let mut app = App::new();
    let window = MyWindowPlugin::new(load_from_file(&"config/global.yaml".to_string()));
    let sprite_config = SpriteConfig::new(load_from_file(&"config/player.yaml".to_string())); 

    app
        .insert_resource(sprite_config)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(renet_client_transport())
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

fn renet_client_transport() -> NetcodeClientTransport {
    let client_id = 0;
    let server_addr = "127.0.0.1:5000".parse().unwrap();
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let authentication = ClientAuthentication::Unsecure {
        protocol_id: 7,
        client_id: client_id,
        user_data: None,
        server_addr 
    };
    NetcodeClientTransport::new(Duration::default(), authentication, socket).unwrap()

}
