use bevy::prelude::*;
use bevy_renet::{
    netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig},
    renet::{ConnectionConfig, RenetServer},
    RenetServerPlugin,
};
use std::time::Duration;
use std::net::UdpSocket;

#[derive(Default)]
pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RenetServerPlugin)
            .add_systems(Startup, setup_server);
    }
}

fn setup_server(mut commands: Commands) {
    let protocol_id = 7;

    let public_addr = "127.0.0.1:5000".parse().unwrap();
    let socket = UdpSocket::bind(public_addr).unwrap();
    let connection_config = ConnectionConfig::default();
    let server_authentication = ServerAuthentication::Unsecure;
    
    let server_config = ServerConfig {
        current_time: Duration::default(),
        authentication: server_authentication,
        max_clients: 10,
        protocol_id,
        public_addresses: vec![public_addr]
    };

    let transport = NetcodeServerTransport::new(
        server_config,
        socket
    )
        .unwrap();

    commands.insert_resource(RenetServer::new(connection_config));
    commands.insert_resource(transport);
}
