use bevy::input_focus::
{
    directional_navigation::{
        self, DirectionalNavigation, DirectionalNavigationMap, DirectionalNavigationPlugin
    },
    InputDispatchPlugin, InputFocus, InputFocusVisible,
};
use bevy::{prelude::* ,app::Plugin};
use game_common::utils::enums::MenuState;

pub struct MyUIPlugin {
    input_dispatch_config: crate::configs::input_dispatch_config::MyInputDispatchConfig,
    directional_navigation_config: crate::configs::directional_navigation_config::MyDirectionalNavigationConfig
}

impl MyUIPlugin {
    pub fn new(input_dispatch_config: crate::configs::input_dispatch_config::MyInputDispatchConfig, directional_navigation_config: crate::configs::directional_navigation_config::MyDirectionalNavigationConfig) -> Self {
        return MyUIPlugin { input_dispatch_config: input_dispatch_config, directional_navigation_config: directional_navigation_config}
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
                    crate::systems::menu_system::menu_action.run_if(not(in_state(MenuState::Disabled))),
                    crate::systems::menu_system::highlight_focused_element.run_if(not(in_state(MenuState::Disabled))),
                    crate::systems::menu_system::menu_navigation_action.run_if(not(in_state(MenuState::Disabled))),
            ))
            .add_systems(
                OnEnter(MenuState::MainMenu), (
                    crate::systems::menu_system::menu_system,
            ))
            .add_systems(
                OnExit(MenuState::MainMenu), crate::systems::menu_system::despawn_menu_button);
    }
}
