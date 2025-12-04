use bevy::{asset::AssetServer, ecs::system::Commands};
use bevy_ecs_tiled::prelude::*;
use bevy::prelude::*;

use crate::configs::map_config::IDX_TO_MAPS;
use crate::configs::{config::MyConfig, player_config::MyPlayerConfig};
use crate::utils::enums::GameState;

pub fn get_current_map(current_map: usize) -> String {
    match IDX_TO_MAPS.get(current_map) {
        Some(mapname) => (*mapname).to_string(),
        None => {
            panic!("Cannot load the map, out of bounds");
        }
    }
}

pub fn spawn_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    my_config: Res<MyConfig>,
    current_game_state: ResMut<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    let map_file = get_current_map(my_config.player_config.current_map);
    let map_handle: Handle<TiledMapAsset> = asset_server.load(map_file);
    commands.spawn((
        TiledMap(map_handle),
        TilemapRenderSettings {
            y_sort: true,
            render_chunk_size: UVec2::new(1, 1),
            ..default()
        }
    ));
    info!("Map spawned at 0,0,0!");
    match current_game_state.get() {
        GameState::Teleporting => next_game_state.set(GameState::Normal),
        _ => {}
    }
}

pub fn print_tile_positions_system(
    map_query: Query<&TiledMap>,
    asset_server: Res<AssetServer>,
) {
    info!("Try map query");
    if let Some(map) = map_query.iter().next() {
        match asset_server.get_load_state(&map.0) {
            Some(bevy::asset::LoadState::Loaded) => {
                info!("✅ DEBUG: TMX Asset is now **LOADED**! Tile systems should be running.");
            }
            Some(bevy::asset::LoadState::Loading) => {
                info!("⌛ DEBUG: TMX Asset is still **LOADING**...");
            }
            Some(bevy::asset::LoadState::NotLoaded) => {
                error!("❌ DEBUG: TMX Asset **NOTLOADED** to load! Check file path and errors.");
            }
            Some(state) => {
                warn!("⚠️ DEBUG: TMX Asset Load State: {:?}", state);
            }
            None => {
                error!("❓ DEBUG: Could not get load state for the map asset handle.");
            }
        }
    };
}
