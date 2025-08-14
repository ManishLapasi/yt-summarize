use bevy::prelude::*;
use crate::utils::enums::CharacterDirection;

#[derive(Component, Debug)]
pub struct AnimationState {
    pub timer: Timer,
    pub is_moving: bool,
    pub current_frame_x: f32,
    pub current_facing_direction: CharacterDirection
}
