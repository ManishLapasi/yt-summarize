use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub enum MenuButtonAction {
    // Startup Menu Options
    New,
    Load,
    // In-Game Menu Options
    Play,
    Save,
    // Common Menu Options
    Settings,
    Quit,
}

#[derive(Debug, Clone, Copy, Event)]
pub struct ExecuteMenuActionEvent(pub MenuButtonAction);

#[derive(Component)]
pub struct Menu; 
