use bevy::prelude::*;

#[derive(Component)]
pub struct CharacterTimer {
    pub timer: Timer
}
const DEFAULT_TIMER_SECONDS: f32 = 0.15;

#[derive(Component, Debug)]
pub struct Character {
    pub movable: bool,
    pub speed: f32,
    pub size: f32,
    pub is_sprinting: bool
}

pub const DEFAULT_CHARACTER: Character = Character {
    movable: false,
    speed: 200.0,
    size: 32.0,
    is_sprinting: false 
};

impl Default for Character {
    fn default() -> Self {
        DEFAULT_CHARACTER
    }
}

impl Default for CharacterTimer {
    fn default() -> Self {
        CharacterTimer { timer: Timer::from_seconds(DEFAULT_TIMER_SECONDS, TimerMode::Repeating) } 
    }
}
