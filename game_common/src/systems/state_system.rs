use bevy::prelude::*;

use crate::utils::enums::{GameState};

pub fn state_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    current_game_state: ResMut<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match current_game_state.get() {
            GameState::StartupMenu => {},
            GameState::Normal => {
                next_game_state.set(GameState::MainMenu);
            },
            GameState::MainMenu => {
                next_game_state.set(GameState::Normal);
            }
            GameState::Paused => next_game_state.set(GameState::Normal),
            _ => {}
        }
    } else if keyboard_input.just_pressed(KeyCode::Enter) {
        match current_game_state.get() {
            GameState::Loading => next_game_state.set(GameState::StartupMenu),
            _ => {}
        }
    }
}
