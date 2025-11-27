use bevy::prelude::*;

#[derive(Component, Debug)]
pub enum MenuButtonAction {
    Play,
    Save,
    Settings,
    Quit,
}

#[derive(Component)]
pub struct Menu; 
