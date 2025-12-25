use bevy::prelude::*;
use game_common::{self, configs::items_config::ItemRegistry, utils::enums::{GameState, InventoryDisplay, Persistable}};
use game_ui::{self, utils::enums::MenuStack};
use bevy::log::tracing_subscriber;
use anyhow::{Result as AnyhowResult, Error as AnyhowError};
use std::path::Path;

fn main() -> AnyhowResult<(), AnyhowError> {
    tracing_subscriber::fmt().init();
    info!("Starting up!"); 
    let config_dir = "../config/";
    let assets_dir = "../assets/";
    let base_save = "new_save.yaml";
    let base_settings = "settings_data.yaml";
    let file_systems = game_common::utils::enums::FileSystems::new(String::from(config_dir), String::from(assets_dir), String::from(base_save), String::from(base_settings));
    let my_config = game_common::configs::config::MyConfig::load(Path::new(&format!("{}/{}", file_systems.config_dir, file_systems.base_save)));
    let settings_config = game_common::configs::config::MySettingsConfig::load(Path::new(&format!("{}/{}", file_systems.config_dir, file_systems.base_settings)));
    let asset_config = game_common::configs::asset_config::MyAssetConfig::new(format!("{}",file_systems.assets_dir));
    let input_dispatch_config = game_ui::configs::input_dispatch_config::MyInputDispatchConfig::new();
    let directional_navigation_config= game_ui::configs::directional_navigation_config::MyDirectionalNavigationConfig::new();

    App::new()
        .insert_resource(file_systems)
        .insert_resource(my_config)
        .insert_resource(settings_config)
        .insert_resource(asset_config)
        .insert_resource(ItemRegistry::new())
        .insert_resource(MenuStack::default())
        .add_plugins(game_common::plugins::default_plugin::MyDefaultPlugin)
        .insert_state(GameState::Startup)
        .insert_state(InventoryDisplay::Hidden)
        .add_plugins(game_common::plugins::map_plugin::MapPlugin)
        .add_plugins(game_common::plugins::character_plugin::CharacterPlugin)
        .add_plugins(game_ui::plugins::ui_plugin::MyUIPlugin::new(input_dispatch_config, directional_navigation_config))
        .add_event::<game_ui::utils::enums::ExecuteMenuActionEvent>()
        .add_event::<game_common::utils::enums::MenuPushEvent>()
        .add_event::<game_common::utils::enums::MenuPopEvent>()
        .add_event::<game_common::utils::enums::MenuPopAllEvent>()
        .add_systems(Startup, (
            game_common::systems::camera_systems::setup_camera,
        ))
        .add_systems(PostStartup, (
            game_ui::systems::menu_system::set_input_focus,
        ))
        .add_systems(Update, (
            game_common::systems::player_systems::player_input_system.run_if(in_state(GameState::Normal)),
            game_common::systems::player_systems::player_movement_system.run_if(in_state(GameState::Normal)),
            game_common::systems::state_system::state_system,
            game_common::utils::helpers::log_state_change.run_if(state_changed::<GameState>),
            //game_common::systems::map_systems::print_tile_positions_system,
            //game_common::systems::camera_systems::camera_follow_player,
        ))
        .add_systems(OnEnter(GameState::Teleporting), (
            game_common::systems::player_systems::spawn_player,
            game_common::systems::map_systems::spawn_map,
        ))
        .run();
    
    Ok(())
}
