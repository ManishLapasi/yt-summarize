use bevy::prelude::*;

#[derive(Component)]
pub enum MenuButtonAction {
    Play,
    Settings,
    Quit,
}

#[derive(Component)]
pub struct Menu; 
