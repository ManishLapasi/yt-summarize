use bevy::prelude::*;

use crate::utils::enums::{GameState, MenuPushEvent, MenuPopEvent, MenuType};

pub fn state_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    current_game_state: ResMut<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut menu_push_action_writer: MessageWriter<MenuPushEvent>,
    mut menu_pop_action_writer: MessageWriter<MenuPopEvent>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match current_game_state.get() {
            GameState::Normal => {
                next_game_state.set(GameState::Menu);
                menu_push_action_writer.write(MenuPushEvent(MenuType::MainMenu));
            },
            GameState::Menu=> {
                menu_pop_action_writer.write(MenuPopEvent());
            }
            GameState::Paused => next_game_state.set(GameState::Normal),
            GameState::Startup => {
                next_game_state.set(GameState::Menu);
                menu_push_action_writer.write(MenuPushEvent(MenuType::StartupMenu));
            },
            _ => {}
        }
    } 
}
