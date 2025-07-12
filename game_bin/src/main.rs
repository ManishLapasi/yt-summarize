use bevy::prelude::*;
mod plugins;
mod utils;
use plugins::window_setup::MyWindowPlugin;
use anyhow::{Result as AnyhowResult, Context as AnyhowContext, Error as AnyhowError};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let mut app = App::new();
    let window = MyWindowPlugin::new(&"src/config/global.yaml".to_string());

    app.add_plugins(window)
        .insert_resource(ClearColor(Color::BLACK))
        .run();
    
    Ok(())
}
