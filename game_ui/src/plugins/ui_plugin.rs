use bevy::input_focus::
{
    directional_navigation::DirectionalNavigationPlugin,
    InputDispatchPlugin, InputFocusVisible,
};
use bevy::{prelude::* ,app::Plugin};
use game_common::utils::enums::GameState;

pub struct MyUIPlugin {
    _input_dispatch_config: crate::configs::input_dispatch_config::MyInputDispatchConfig,
    _directional_navigation_config: crate::configs::directional_navigation_config::MyDirectionalNavigationConfig
}

impl MyUIPlugin {
    pub fn new(input_dispatch_config: crate::configs::input_dispatch_config::MyInputDispatchConfig, directional_navigation_config: crate::configs::directional_navigation_config::MyDirectionalNavigationConfig) -> Self {
        return MyUIPlugin { _input_dispatch_config: input_dispatch_config, _directional_navigation_config: directional_navigation_config}
    }
}

impl Plugin for MyUIPlugin {
    fn build(&self, app:&mut App) {
        app
            .insert_resource(InputFocusVisible(true))
            .add_plugins((
                InputDispatchPlugin {
                },
                DirectionalNavigationPlugin {
                }
            ))
            .add_systems(
                Update, (
                    crate::systems::menu_system::highlight_focused_element.run_if(in_state(GameState::MainMenu).or(in_state(GameState::StartupMenu))),
                    crate::systems::menu_system::menu_navigation_action.run_if(in_state(GameState::MainMenu).or(in_state(GameState::StartupMenu))),
                    crate::systems::menu_system::execute_menu_action
            ))
            .add_systems(
                OnEnter(GameState::MainMenu), crate::systems::menu_system::menu_system
            )
            .add_systems(
                OnEnter(GameState::StartupMenu), crate::systems::menu_system::menu_system
            )
            .add_systems(
                OnExit(GameState::MainMenu), crate::systems::menu_system::despawn_menu_button
            )
            .add_systems(
                OnExit(GameState::StartupMenu), crate::systems::menu_system::despawn_menu_button
            );

    }
}
