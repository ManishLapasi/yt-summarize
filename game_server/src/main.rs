use bevy::prelude::*;
use anyhow::{Result as AnyhowResult, Error as AnyhowError};
mod server;

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let mut app = App::new();

    app
        .add_plugins(MinimalPlugins)
        .add_plugins(server::server_plugin::ServerPlugin)
        .run();

    Ok(())
}
