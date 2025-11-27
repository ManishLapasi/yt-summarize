use bevy::state::app::StatesPlugin;
use bevy::{prelude::* ,app::Plugin, DefaultPlugins};
use crate::configs::window_config::MyWindowConfig;
use crate::configs::asset_config::MyAssetConfig;


pub struct MyDefaultPlugin {
    window_config: MyWindowConfig,
    asset_config: MyAssetConfig,
}

impl MyDefaultPlugin {
    pub fn new(window_config: MyWindowConfig, asset_config: MyAssetConfig) -> Self {
        return MyDefaultPlugin { 
            window_config: window_config,
            asset_config: asset_config,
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
                            resolution: (self.window_config.window_width, self.window_config.window_height).into(),
                            resizable: self.window_config.resizable,
                            present_mode: self.window_config.present_mode,
                            ..default()}),
                        ..default()
                    })
                .set(
                    AssetPlugin {
                        file_path: self.asset_config.file_path.clone(),
                        ..default()
                    })
                .set(
                    StatesPlugin::default()
                )
        );
    }
}
