use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub enum MenuButtonAction {
    // Startup Menu Options
    New,
    Load,
    LoadFromFile,
    // In-Game Menu Options
    Play,
    Save,
    // Common Menu Options
    Settings,
    Quit,
}

#[derive(Component, Debug, Clone)]
pub struct MenuButtonName {
    pub name: String
}

#[derive(Debug, Clone, Event)]
pub struct ExecuteMenuActionEvent(pub MenuButtonAction, pub Option<String>);

#[derive(Component)]
pub struct Menu; 
