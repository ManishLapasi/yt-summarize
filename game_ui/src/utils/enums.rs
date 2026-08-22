use bevy::prelude::*;
use game_common::utils::enums::MenuType;

#[derive(Component)]
pub struct Menu; 

#[derive(Component, Clone)]
pub struct Active;



#[derive(Resource)]
pub struct MenuStack {
    pub menu_stack: Vec<(MenuType,Vec<Entity>)>
}

impl Default for MenuStack {
    fn default() -> Self {
        return MenuStack { menu_stack: vec![] };
    }
}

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

#[derive(Debug, Clone, Message)]
pub struct ExecuteMenuActionEvent(pub MenuButtonAction, pub Option<String>);


