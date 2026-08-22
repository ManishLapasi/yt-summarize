use std::{fs, path::Path};

use bevy::{
    app::AppExit, color::palettes::css::{BLUE, CRIMSON, GREEN, WHITE}, input_focus::{ FocusCause, InputFocus, InputFocusVisible, directional_navigation::{DirectionalNavigation, DirectionalNavigationMap} }, math::CompassOctant, prelude::*
};
use game_common::{configs::config::{MyConfig, MySettingsConfig}, utils::enums::{FileSystems, GameState, MenuStack, MenuPopEvent, MenuPopAllEvent, MenuPushEvent, MenuType, Persistable}};
use crate::utils::enums::{Active, ExecuteMenuActionEvent, Menu, MenuButtonAction, MenuButtonName};

pub fn menu_skeleton(
    commands: &mut Commands,
    buttons: Vec<(MenuButtonAction, MenuButtonName)>
) -> (Entity, Vec<Entity>) {
    let menu_window = commands.spawn((
        Menu,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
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
            font_size: FontSize::Px(33.0),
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
    return (menu_window, button_entities);
}

pub fn buttons(menu_type: &MenuType, config_dir: &String) -> Option<Vec<(MenuButtonAction, MenuButtonName)>> {
    match menu_type {
        MenuType::StartupMenu => {
            Some(vec![
                (MenuButtonAction::New, MenuButtonName{name: String::from("New")}),
                (MenuButtonAction::Load, MenuButtonName{name: String::from("Load")}),
                (MenuButtonAction::Settings, MenuButtonName{name: String::from("Settings")}),
                (MenuButtonAction::Quit, MenuButtonName{name: String::from("Quit")}),
            ])
        },
        MenuType::MainMenu => {
            Some(vec![
                (MenuButtonAction::Play, MenuButtonName{name: String::from("Play")}),
                (MenuButtonAction::Save, MenuButtonName{name: String::from("Save")}),
                (MenuButtonAction::Settings, MenuButtonName{name: String::from("Settings")}),
                (MenuButtonAction::Quit, MenuButtonName{name: String::from("Quit")}),
            ])
        },
        MenuType::LoadMenu => {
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

pub fn set_input_focus(
    mut commands: Commands,
    menu_stack: ResMut<MenuStack>,
    mut input_focus: ResMut<InputFocus>,
) {
    set_input_focus_helper(&mut commands, &menu_stack, &mut input_focus);
}

pub fn set_input_focus_helper(
    commands: &mut Commands,
    menu_stack: &MenuStack,
    input_focus: &mut InputFocus,
) {
    if menu_stack.menu_stack.len() == 0 {
        info!("Empty Menu Stack, can't set a focus");
        return;
    }
    match menu_stack.menu_stack.last() {
        Some(last_menu) => {
            let (_last_menu_type, last_menu_entities) = last_menu;
            if last_menu_entities.iter().len() == 0 { return; }
            for button_entity in &last_menu_entities[1..] {
                commands.entity(*button_entity).insert(Active);
            }
            commands.entity(last_menu_entities[0]).insert(Visibility::Visible);
            info!("Setting input focus to {:#?}", last_menu_entities[0]);
            input_focus.set(last_menu_entities[1], FocusCause::Navigated);
        },
        None => {
            info!("Empty Menu Stack, can't set a focus");
        }
    }
}

pub fn push_onto_stack(
    commands: &mut Commands,
    menu_type: MenuType,
    menu_stack: &mut MenuStack,
    menu_window: Entity,
    button_entities: &Vec<Entity>,
    input_focus: &mut InputFocus,
    directional_nav_map: &mut DirectionalNavigationMap,
) {
    directional_nav_map.add_looping_edges(&button_entities, CompassOctant::South);
    info!("Menu window: {:#?}, Buttons: {:#?}", menu_window, button_entities);
    match menu_stack.menu_stack.last() {
        Some(last_menu) => {
            let (_last_menu_type, last_menu_entities) = last_menu;
            if last_menu_entities.iter().len() == 0 { return; }
            for button_entity in &last_menu_entities[1..] {
                commands.entity(*button_entity).remove::<Active>();
            }
            commands.entity(last_menu_entities[0]).insert(Visibility::Hidden);
        },
        None => {
            info!("Menu empty before push, so no need to remove `Active`");
        }
    }
    menu_stack.menu_stack.push((menu_type, std::iter::once(menu_window).chain(button_entities.clone().into_iter()).collect()));
    set_input_focus_helper(commands, menu_stack, input_focus);
}

pub fn pop_all_from_stack(
    commands: &mut Commands,
    menu_stack: &mut MenuStack,
    _input_focus: &mut InputFocus,
) {
    while menu_stack.menu_stack.len() > 0 {
        match menu_stack.menu_stack.pop() {
            Some(last_menu) => {
                let (_last_menu_type, last_menu_entities) = last_menu;
                if last_menu_entities.iter().len() == 0 { return; }
                commands.entity(last_menu_entities[0]).despawn();
            },
            None => {
                info!("Somehow an empty menu got added to the stack, possible bug");
                return;
            }
        }
    }
}

pub fn pop_from_stack(
    commands: &mut Commands,
    menu_stack: &mut MenuStack,
    input_focus: &mut InputFocus,
) {
    match menu_stack.menu_stack.last() {
        Some(last_menu) => {
            info!("#{:?}", last_menu);
            /*
            let (last_menu_type, _last_menu_entities) = last_menu;
            match last_menu_type {
                MenuType::StartupMenu => {
                    info!("Not allowed to pop!");
                    return;
                }
                _ => {
                    info!("Safe to pop");
                }
            }
            */
        },
        None => {
            info!("Menu stack empty, nothing to pop!");
            return;
        }
    }
    match menu_stack.menu_stack.pop() {
        Some(last_menu) => {
            info!("Popping #{:?}", last_menu);
            let (_last_menu_type, last_menu_entities) = last_menu;
            if last_menu_entities.iter().len() == 0 { return; }
            commands.entity(last_menu_entities[0]).despawn();
        },
        None => {
            info!("Somehow an empty menu got added to the stack, possible bug");
            return;
        }
    }
    match menu_stack.menu_stack.last() {
        Some(last_menu) => {
            let (_last_menu_type, last_menu_entities) = last_menu;
            if last_menu_entities.iter().len() == 0 { return; }
            set_input_focus_helper(commands, menu_stack, input_focus);
        },
        None => {
            info!("Menu empty after pop, so no need to set explicit focus");
        }
    }   
}

pub fn menu_navigation_action (
    input_focus_visible: Res<InputFocusVisible>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut menu_action_writer: MessageWriter<ExecuteMenuActionEvent>,
    mut directional_navigation: DirectionalNavigation,
    query: Query<(Entity, &MenuButtonAction, &MenuButtonName), With <Active>>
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
            if input_focus.get() == Some(entity) && input_focus_visible.0 {
                info!("Executing {:#?}", menu_button_action);
                menu_action_writer.write(ExecuteMenuActionEvent(*menu_button_action, Some(menu_button_name.name.to_string())));
                return;
            }
        }
        info!("No entity found!");
    }
}

pub fn execute_menu_action (
    mut menu_action_events: MessageReader<ExecuteMenuActionEvent>,
    mut menu_push_action_writer: MessageWriter<MenuPushEvent>,
    mut menu_pop_action_writer: MessageWriter<MenuPopEvent>,
    mut menu_pop_all_action_writer: MessageWriter<MenuPopAllEvent>,
    mut my_config: ResMut<MyConfig>,
    settings_config: Res<MySettingsConfig>,
    mut file_systems: ResMut<FileSystems>,
    mut game_state: ResMut<NextState<GameState>>,
    mut app_exit_events: MessageWriter<AppExit>
) {
    for event in menu_action_events.read() {
        match event.0 {
            MenuButtonAction::Play => {
                game_state.set(GameState::Normal);
                menu_pop_action_writer.write(MenuPopEvent());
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
                menu_push_action_writer.write(MenuPushEvent(MenuType::LoadMenu));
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
                menu_pop_action_writer.write(MenuPopEvent());
                menu_pop_all_action_writer.write(MenuPopAllEvent());
                game_state.set(GameState::Teleporting);
            },
            MenuButtonAction::New => {
                info!("Starting new game");
                menu_pop_all_action_writer.write(MenuPopAllEvent());
                game_state.set(GameState::Teleporting);
            }
        }
    }
}

pub fn execute_menu_push_action(
    mut menu_push_action_events: MessageReader<MenuPushEvent>,
    file_systems: Res<FileSystems>,
    mut directional_nav_map: ResMut<DirectionalNavigationMap>,
    mut input_focus: ResMut<InputFocus>,
    mut menu_stack: ResMut<MenuStack>,
    mut commands: Commands,
) {
    for event in menu_push_action_events.read() {
        let menu_type = event.0;
        let buttons: Vec<(MenuButtonAction, MenuButtonName)> = match buttons(&menu_type, &file_systems.config_dir) {
            Some(_buttons) => _buttons,
            None => {return;}
        };
        let (menu_window, button_entities) = menu_skeleton(&mut commands, buttons);
        push_onto_stack(&mut commands, menu_type, &mut menu_stack, menu_window, &button_entities, &mut input_focus, &mut directional_nav_map);
    }
}

pub fn execute_menu_pop_action(
    mut menu_pop_action_events: MessageReader<MenuPopEvent>,
    mut menu_pop_all_action_events: MessageReader<MenuPopAllEvent>,
    mut input_focus: ResMut<InputFocus>,
    mut menu_stack: ResMut<MenuStack>,
    mut commands: Commands,
    mut game_state: ResMut<NextState<GameState>>
) {
    for _event in menu_pop_action_events.read() {
        info!("Executing pop action!");
        pop_from_stack(&mut commands, &mut menu_stack, &mut input_focus);
        if menu_stack.menu_stack.len() == 0 {
            game_state.set(GameState::Normal);
        }
    }
    for _event in menu_pop_all_action_events.read() {
        info!("Executing pop all action!");
        pop_all_from_stack(&mut commands, &mut menu_stack, &mut input_focus);
        if menu_stack.menu_stack.len() == 0 {
            game_state.set(GameState::Teleporting);
        }
    }
}

pub fn highlight_focused_element(
    input_focus: Res<InputFocus>,
    input_focus_visible: Res<InputFocusVisible>,
    mut query: Query<(Entity, &mut BackgroundColor), With <Button>>,
) {
    for (entity, mut background_color) in query.iter_mut() {
        if input_focus.get() == Some(entity) && input_focus_visible.0 {
            *background_color= BLUE.into();
        } else {
            *background_color= WHITE.into();
        }
    }
}
