use bevy::prelude::*;

#[derive(States, Hash, Eq, PartialEq, Clone, Debug, Default)]
pub enum GameState {
    #[default]
    Normal,
    Paused,
    Menu
}
#[derive(Debug)]
pub enum CharacterDirection {
    Up,
    Down,
    Left,
    Right
}

#[derive(States, Hash, Eq, PartialEq, Clone, Debug, Default)]
#[derive(Component)]
pub enum MenuState{
    #[default]
    Disabled,
    MainMenu,
}
