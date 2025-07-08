
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameStateEnum {
    Running,
    Paused,
    GameOver,
}

pub mod utils;
pub mod character_utils;
