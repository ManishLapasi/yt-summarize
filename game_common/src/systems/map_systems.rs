use bevy::{asset::AssetServer, ecs::system::Commands};
use bevy_ecs_tiled::prelude::*;
use bevy::prelude::*;

pub fn spawn_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    let map_handle: Handle<TiledMapAsset> = asset_server.load("map2.tmx");
    commands.spawn((
        TiledMap(map_handle),
        TilemapRenderSettings {
            y_sort: true,
            render_chunk_size: UVec2::new(1, 1),
            ..default()
        }
    ));
    info!("Map spawned at 0,0,0!");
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
