use bevy::state::app::StatesPlugin;
use bevy::{prelude::* ,app::Plugin, DefaultPlugins};
use crate::plugins::window_plugin::{MyWindowPlugin};
use crate::plugins::asset_plugin::{MyAssetPlugin};


pub struct MyDefaultPlugin {
    window_plugin: MyWindowPlugin,
    asset_plugin: MyAssetPlugin,
}

impl MyDefaultPlugin {
    pub fn new(window_plugin: MyWindowPlugin, asset_plugin: MyAssetPlugin) -> Self {
        return MyDefaultPlugin { 
            window_plugin: window_plugin,
            asset_plugin: asset_plugin,
        }
    }
}

impl Plugin for MyDefaultPlugin {
    fn build(&self, app:&mut App) {
        app.add_plugins(
            DefaultPlugins
                .set(
                    WindowPlugin {
                        primary_window: Some ( Window {
                            title: "my game".to_string(),
                            resolution: (self.window_plugin.window_width, self.window_plugin.window_height).into(),
                            resizable: self.window_plugin.resizable,
                            present_mode: self.window_plugin.present_mode,
                            ..default()}),
                        ..default()
                    })
                .set(
                    AssetPlugin {
                        file_path: self.asset_plugin.file_path.clone(),
                        ..default()
                    })
                .set(
                    StatesPlugin::default()
                )
        );
    }
}
