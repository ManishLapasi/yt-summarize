use bevy::prelude::*;
use crate::utils::enums::CharacterDirection;

#[derive(Component, Debug)]
pub struct AnimationState {
    pub is_moving: bool,
    pub current_frame_x: f32,
    pub current_facing_direction: CharacterDirection
}

const DEFAULT_ANIMATION_STATE: AnimationState = AnimationState {
    is_moving: false,
    current_frame_x: 1.0,
    current_facing_direction: CharacterDirection::Down,
};

impl Default for AnimationState {
    fn default() -> Self {
        DEFAULT_ANIMATION_STATE 
    }
}


