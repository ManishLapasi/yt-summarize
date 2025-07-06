pub const WINDOW_HEIGHT: f32 = 800.0;
pub const WINDOW_WIDTH: f32 = 800.0;
pub const PLAYER_SIZE: f32 = 50.0;
pub const PLAYER_SPEED: f32 = 200.0;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameStateEnum {
    Running,
    Paused,
    GameOver,
}



