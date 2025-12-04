use bevy::diagnostic::{DiagnosticsPlugin, FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use bevy::state::app::StatesPlugin;
use bevy::{prelude::* ,app::Plugin, DefaultPlugins};
use crate::configs::config::MySettingsConfig;
use crate::configs::asset_config::MyAssetConfig;

pub struct MyDefaultPlugin; 

impl Plugin for MyDefaultPlugin {
    fn build(&self, app:&mut App) {
        let settings_config = app.world().resource::<MySettingsConfig>();
        let asset_config = app.world().resource::<MyAssetConfig>();
        app.add_plugins(
            DefaultPlugins
                .set(
                    WindowPlugin {
                        primary_window: Some ( Window {
                            title: "my game".to_string(),
                            resolution: (settings_config.window_config.window_width, settings_config.window_config.window_height).into(),
                            resizable: settings_config.window_config.resizable,
                            present_mode: settings_config.window_config.present_mode,
                            ..default()}),
                        ..default()
                    })
                .set(
                    AssetPlugin {
                        file_path: asset_config.file_path.clone(),
                        ..default()
                    })
                .set(
                    StatesPlugin::default()
                )
                .set(
                    DiagnosticsPlugin::default(),
                )
        );
        //.add_plugins((
        //    FrameTimeDiagnosticsPlugin::default(), 
        //    LogDiagnosticsPlugin::default()
        //));
    }
}
