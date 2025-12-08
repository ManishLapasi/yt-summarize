use bevy::prelude::*;

use crate::utils::enums::{FileSystems, GameState, MenuState};

pub fn state_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    current_game_state: ResMut<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut next_menu_state: ResMut<NextState<MenuState>>
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match current_game_state.get() {
            GameState::Normal => {
                next_game_state.set(GameState::Menu);
                next_menu_state.set(MenuState::MainMenu);
            },
            GameState::Menu=> {
                next_game_state.set(GameState::Normal);
                next_menu_state.set(MenuState::Normal);
            }
            GameState::Paused => next_game_state.set(GameState::Normal),
            _ => {}
        }
    } 
}
