use bevy::app::Plugin;
use bevy_ecs_tiled::tiled::TiledPlugin;
use bevy_ecs_tilemap::TilemapPlugin;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((
            TilemapPlugin,
            TiledPlugin::default()
        ));
    }
}
