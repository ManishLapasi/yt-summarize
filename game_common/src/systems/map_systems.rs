use bevy::{asset::AssetServer, ecs::system::Commands};
use bevy_ecs_tiled::prelude::*;
use bevy_ecs_tiled::tiled::event::MapCreated;
use bevy::prelude::*;

pub fn spawn_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    let map_handle: Handle<TiledMapAsset> = asset_server.load("map1.tmx");
    commands.spawn((
        TiledMap(map_handle),
        TilemapRenderSettings {
            y_sort: true,
            render_chunk_size: UVec2::new(100, 100),
            ..default()
        }
    ));
}
