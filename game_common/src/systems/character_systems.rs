use bevy::{math::Vec3, prelude::*};
use crate::components::{character_component::Character, animation_state_component::AnimationState};
use crate::configs::config::MyConfig;
use crate::utils::enums::CharacterDirection;

pub fn character_movement_system(
    mut query: Query<(
        &Character,
        &mut AnimationState,
        &mut Transform
    )>,
    mut my_config: ResMut<MyConfig>,
    time: Res<Time>
) {
    for (character, mut animation_state, mut transform) in query.iter_mut() {
        if !character.movable || !animation_state.is_moving {
            animation_state.current_frame_x = 1.0;
            continue;
        }
        let mut movement_vector = Vec3::ZERO;
        match animation_state.current_facing_direction {
            CharacterDirection::Down => movement_vector.y = -1.0,
            CharacterDirection::Left => movement_vector.x = -1.0,
            CharacterDirection::Right => movement_vector.x = 1.0,
            CharacterDirection::Up => movement_vector.y = 1.0,
        }
        let movement_delta = movement_vector * character.speed * time.delta_secs();
        transform.translation += movement_delta;
        my_config.player_config.pos = (my_config.player_config.pos.0 + movement_delta.x, my_config.player_config.pos.1 + movement_delta.y);
    }
}

pub fn character_animation_system(
    mut query: Query<(
        &mut AnimationState,
        &mut Sprite,
    ), With<Character>>,
    time: Res<Time>
) {
    for (mut animation_state, mut sprite) in query.iter_mut() {
        let frames_per_row = 3;
        if !animation_state.is_moving {
            animation_state.current_frame_x = 1.0;
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index = match animation_state.current_facing_direction {
                        CharacterDirection::Up => 3 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Down => 0 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Left => 1 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Right => 2 * frames_per_row + animation_state.current_frame_x as usize 
                };
            }
            return;
        }
        animation_state.timer.tick(time.delta());
        if animation_state.timer.finished() {
            animation_state.current_frame_x = (animation_state.current_frame_x + 1.0) % frames_per_row as f32;
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index = match animation_state.current_facing_direction {
                        CharacterDirection::Up => 3 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Down => 0 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Left => 1 * frames_per_row + animation_state.current_frame_x as usize, 
                        CharacterDirection::Right => 2 * frames_per_row + animation_state.current_frame_x as usize 
                };
            }
        }
    }
}
