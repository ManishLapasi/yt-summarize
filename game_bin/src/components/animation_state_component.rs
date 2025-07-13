use bevy::prelude::*;

#[derive(Component, Debug)]
pub struct AnimationState {
    pub timer: Timer,
    pub frame_duration: f32,
    pub is_moving: bool,
    pub current_frame_x: f32,
    pub current_frame_y: f32
}
