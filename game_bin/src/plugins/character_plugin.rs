use bevy::{a11y::accesskit::Vec2, prelude::*};
use crate::components::{character_component::Character, animation_state_component::AnimationState};
use bevy::sprite::TextureAtlas;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            character_movement_system,
            character_animation_system
        ));
    }
}

fn character_movement_system(
    mut query: Query<(
        &Character,
        &mut AnimationState,
        &mut Transform
    )>,
    time: Res<Time>
) {
    for (character, mut animation_state, mut transform) in query.iter_mut() {
        if !character.movable || !animation_state.is_moving {
            animation_state.current_frame_x = 1.0;
            continue;
        }
        let mut direction_2d = Vec2::ZERO;
        match animation_state.current_frame_y as u32 {
            0 => direction_2d.y = -1.0,
            1 => direction_2d.x = -1.0,
            2 => direction_2d.x = 1.0,
            3 => direction_2d.y = 1.0,
            _ => {}
        }
        let movement_delta = Vec3::new(direction_2d.x as f32, direction_2d.y as f32, 0.0) * character.speed * time.delta_seconds();
        transform.translation += movement_delta;
    }
}

fn character_animation_system(
    mut query: Query<(
        &mut AnimationState,
        &mut TextureAtlas,
    ), With<Character>>,
    time: Res<Time>
) {
    for (mut animation_state, mut texture_atlas_component) in query.iter_mut() {
        animation_state.timer.tick(time.delta());
        if animation_state.timer.finished() {
            let frames_per_row = 3;
            if animation_state.is_moving {
                animation_state.current_frame_x = (animation_state.current_frame_x + 1.0) % frames_per_row as f32;
                texture_atlas_component.index = animation_state.current_frame_y as usize * frames_per_row + animation_state.current_frame_x as usize;
            } else {
                animation_state.current_frame_x = 1.0;
                texture_atlas_component.index = animation_state.current_frame_y as usize * frames_per_row + animation_state.current_frame_x as usize;
            }
        }
    }
}
