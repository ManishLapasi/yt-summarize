use std::{fs, path::Path};

use bevy::{
    app::AppExit, color::palettes::css::{CRIMSON, GREEN, WHITE, BLUE}, input_focus::{ directional_navigation::{DirectionalNavigation, DirectionalNavigationMap}, InputFocus, InputFocusVisible }, math::CompassOctant, prelude::*
};
use game_common::{configs::config::{MyConfig, MySettingsConfig}, utils::enums::{FileSystems, GameState, MenuState, Persistable}};
use crate::utils::enums::{ExecuteMenuActionEvent, Menu, MenuButtonAction, MenuButtonName, MenuStack};

pub fn buttons(menu_state: &MenuState, config_dir: &String) -> Option<Vec<(MenuButtonAction, MenuButtonName)>> {
    match menu_state {
        MenuState::StartupMenu => {
            Some(vec![
                (MenuButtonAction::New, MenuButtonName{name: String::from("New")}),
                (MenuButtonAction::Load, MenuButtonName{name: String::from("Load")}),
                (MenuButtonAction::Settings, MenuButtonName{name: String::from("Settings")}),
                (MenuButtonAction::Quit, MenuButtonName{name: String::from("Quit")}),
            ])
        },
        MenuState::MainMenu => {
            Some(vec![
                (MenuButtonAction::Play, MenuButtonName{name: String::from("Play")}),
                (MenuButtonAction::Save, MenuButtonName{name: String::from("Save")}),
                (MenuButtonAction::Settings, MenuButtonName{name: String::from("Settings")}),
                (MenuButtonAction::Quit, MenuButtonName{name: String::from("Quit")}),
            ])
        },
        MenuState::Loading => {
            let mut file_names = Vec::new();
            for entry in fs::read_dir(Path::new(&format!("{}/saves", &config_dir))).ok()? {
                let path = entry.ok()?.path();
                if path.is_file() {
                    if let Some(name) = path.file_name() {
                        file_names.push(name.to_string_lossy().into_owned());
                    }
                }
            }
            info!("save_files - {:#?}", file_names);
            Some(file_names.into_iter().map(|file_name| {
                (MenuButtonAction::LoadFromFile, MenuButtonName{name: file_name.clone()})
            }).collect())
        }
        _ => None
    }
}

pub fn menu_system(
    menu_state : Res<State<MenuState>>,
    file_systems: Res<FileSystems>,
    mut commands: Commands,
    mut directional_nav_map: ResMut<DirectionalNavigationMap>,
    mut input_focus: ResMut<InputFocus>,
    mut menu_stack: ResMut<MenuStack>
) {
    let buttons: Vec<(MenuButtonAction, MenuButtonName)> = match buttons(menu_state.get(), &file_systems.config_dir) {
        Some(_buttons) => _buttons,
        None => {return;}
    };
    let menu_window = commands.spawn((
        Menu,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Visibility::Visible
    )).id();
    let menu_layout = commands.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(CRIMSON.into()),
    )).id();
    commands.entity(menu_window).add_child(menu_layout);
    let button_node = Node {
        width: Val::Px(300.00),
        height: Val::Px(65.00),
        margin: UiRect::all(Val::Px(20.00)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let button_text_style = (
        TextFont {
            font_size: 33.0,
            ..default()
        },
        TextColor(GREEN.into()),
    );
    let button_entities: Vec<Entity> = buttons.into_iter().map(|button| {
        let _button_id = commands.spawn((
            Button,
            button_node.clone(),
            BackgroundColor(WHITE.into()),
            button.0,
            button.1.clone(),
            children![(Text::new(button.1.name), button_text_style.clone())]
        ))
        .id();
        commands.entity(menu_layout).add_child(_button_id);
        _button_id
        })
    .collect();
    directional_nav_map.add_looping_edges(&button_entities, CompassOctant::South);
    info!("Menu window: {:#?}, Buttons: {:#?}", menu_window, button_entities);
    menu_stack.menu_stack.push(menu_window);
    input_focus.set(button_entities[0]);
}

pub fn menu_navigation_action (
    input_focus_visible: Res<InputFocusVisible>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut menu_action_writer: EventWriter<ExecuteMenuActionEvent>,
    mut directional_navigation: DirectionalNavigation,
    query: Query<(Entity, &MenuButtonAction, &MenuButtonName), With <Button>>
) {
    if keyboard_input.just_pressed(KeyCode::ArrowDown) {
        match directional_navigation.navigate(CompassOctant::South) {
            Ok(entity) => {
                info!("Navigated to {entity}")
            }
            Err(e) => {
                info!("Error navigating - {}", e)
            }
        }
    } else if keyboard_input.just_pressed(KeyCode::ArrowUp)  {
        match directional_navigation.navigate(CompassOctant::North) {
            Ok(entity) => {
                info!("Navigated to {entity}")
            }
            Err(e) => {
                info!("Error navigating - {}", e)
            }
        }
    } else if keyboard_input.just_pressed(KeyCode::Enter) {
        let input_focus = directional_navigation.focus;
        for (entity, menu_button_action, menu_button_name) in query.iter() {
            if input_focus.0 == Some(entity) && input_focus_visible.0 {
                info!("Executing {:#?}", menu_button_action);
                menu_action_writer.write(ExecuteMenuActionEvent(*menu_button_action, Some(menu_button_name.name.to_string())));
                return;
            }
        }
        info!("No entity found!");
    }
}

pub fn execute_menu_action (
    mut menu_action_events: EventReader<ExecuteMenuActionEvent>,
    mut my_config: ResMut<MyConfig>,
    settings_config: Res<MySettingsConfig>,
    mut file_systems: ResMut<FileSystems>,
    mut game_state: ResMut<NextState<GameState>>,
    mut menu_state : ResMut<NextState<MenuState>>,
    mut app_exit_events: EventWriter<AppExit>
) {
    for event in menu_action_events.read() {
        match event.0 {
            MenuButtonAction::Play => {
                game_state.set(GameState::Normal);
                menu_state.set(MenuState::Normal);
            }
            MenuButtonAction::Save => {
                info!("Saving game data to {:#?} ...", file_systems.base_save);
                my_config.save(&Path::new(&format!("{}/{}/{}", file_systems.config_dir, "saves", file_systems.base_save)));
            }
            MenuButtonAction::Quit => {
                info!("Quitting game");
                app_exit_events.write(AppExit::Success);
            }
            MenuButtonAction::Settings => {
                info!("Saving current settings...");
                settings_config.save(&Path::new(&format!("{}/{}", file_systems.config_dir, file_systems.base_settings)));
            }
            MenuButtonAction::Load => {
                info!("Spawning Load Menu");
                menu_state.set(MenuState::Loading);
            },
            MenuButtonAction::LoadFromFile => {
                info!("Loading from file");
                match &event.1 {
                    Some(file_name) => {
                        info!("Loading from file {:#?}", file_name);
                        *my_config = MyConfig::load(&Path::new(&format!("{}/{}/{}", file_systems.config_dir, "saves", file_name)));
                        file_systems.base_save = String::from(file_name);
                    },
                    None => {}
                }
                menu_state.set(MenuState::Normal);
                game_state.set(GameState::Teleporting);
            },
            MenuButtonAction::New => {
                info!("Starting new game");
                menu_state.set(MenuState::Normal);
                game_state.set(GameState::Teleporting);
            }
        }
    }
}

pub fn highlight_focused_element(
    input_focus: Res<InputFocus>,
    input_focus_visible: Res<InputFocusVisible>,
    mut query: Query<(Entity, &mut BackgroundColor), With <Button>>,
) {
    for (entity, mut background_color) in query.iter_mut() {
        if input_focus.0 == Some(entity) && input_focus_visible.0 {
            *background_color= BLUE.into();
        } else {
            *background_color= WHITE.into();
        }
    }
}

pub fn despawn_menu_button(
    mut commands: Commands,
    mut menu_stack: ResMut<MenuStack>,
    query: Query<Entity, With<Menu>>,
) {
    match menu_stack.menu_stack.pop() {
        Some(entity) => info!("Despawning Menu - {:#?}", entity),
        None => info!("No Menu to despawn!")
    };
    for entity in query.iter() {
        info!("Despawning {:#?}", entity);
        commands.entity(entity).despawn();
    }
}
