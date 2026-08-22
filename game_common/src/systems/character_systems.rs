use bevy::{math::Vec3, prelude::*};
use crate::components::character_component::CharacterTimer;
use crate::components::player_component::Player;
use crate::components::{character_component::Character, animation_state_component::AnimationState};
use crate::utils::enums::CharacterDirection;

pub fn apply_character_movement(
    current_facing_direction: &CharacterDirection,
    speed: f32,
    delta_time: f32
) -> Vec3 {
    let mut movement_vector = Vec3::ZERO;
    match current_facing_direction {
        CharacterDirection::Down => movement_vector.y = -1.0,
        CharacterDirection::Left => movement_vector.x = -1.0,
        CharacterDirection::Right => movement_vector.x = 1.0,
        CharacterDirection::Up => movement_vector.y = 1.0,
    }
    return movement_vector * speed * delta_time;
}

pub fn character_movement_system(
    mut query: Query<(
        &Character,
        &mut AnimationState,
        &mut Transform
    ), Without<Player>>,
    time: Res<Time>
) {
    for (character, mut animation_state, mut transform) in query.iter_mut() {
        if !character.movable || !animation_state.is_moving {
            animation_state.current_frame_x = 1.0;
            continue;
        }
        let movement_delta = match character.is_sprinting {
            true => apply_character_movement(&animation_state.current_facing_direction, 2.0*character.speed, time.delta_secs()),
            false => apply_character_movement(&animation_state.current_facing_direction, character.speed, time.delta_secs()),
        };
        transform.translation += movement_delta;
    }
}

pub fn character_animation_system(
    mut query: Query<(
        &mut AnimationState,
        &mut CharacterTimer,
        &mut Sprite,
    ), With<Character>>,
    time: Res<Time>
) {
    for (mut animation_state, mut character_timer, mut sprite) in query.iter_mut() {
        let frames_per_row = 3;
        if !animation_state.is_moving {
            animation_state.current_frame_x = 1.0;
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index = match animation_state.current_facing_direction {
                        CharacterDirection::Down => 0 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Left => 1 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Right => 2 * frames_per_row + animation_state.current_frame_x as usize,
                        CharacterDirection::Up => 3 * frames_per_row + animation_state.current_frame_x as usize, 
                };
            }
            return;
        }
        character_timer.timer.tick(time.delta());
        if character_timer.timer.is_finished() {
            animation_state.current_frame_x = (animation_state.current_frame_x + 1.0) % frames_per_row as f32;
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index = match animation_state.current_facing_direction {
                        CharacterDirection::Down => 0 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Left => 1 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Right => 2 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Up => 3 * frames_per_row + animation_state.current_frame_x as usize, 
                };
            }
        }
    }
}
