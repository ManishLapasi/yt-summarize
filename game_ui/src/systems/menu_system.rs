use std::path::Path;

use bevy::{
    app::AppExit, color::palettes::css::{CRIMSON, GREEN, WHITE, BLUE}, input_focus::{ directional_navigation::{DirectionalNavigation, DirectionalNavigationMap}, InputFocus, InputFocusVisible }, math::CompassOctant, prelude::*
};
use game_common::{configs::config::{MyConfig, MySettingsConfig}, utils::enums::{GameState, Persistable}};
use crate::{systems::menu_system, utils::enums::{ExecuteMenuActionEvent, Menu, MenuButtonAction}};

pub fn menu_system(
    game_state: Res<State<GameState>>,
    mut commands: Commands,
    mut directional_nav_map: ResMut<DirectionalNavigationMap>,
    mut input_focus: ResMut<InputFocus>
) {
    let buttons: Vec<(MenuButtonAction, &'static str)> = match game_state.get() {
        GameState::StartupMenu => {
            vec![
                (MenuButtonAction::New, "New"),
                (MenuButtonAction::Load, "Load"),
                (MenuButtonAction::Settings, "Settings"),
                (MenuButtonAction::Quit, "Quit"),
            ]
        },
        GameState::MainMenu => {
            vec![
                (MenuButtonAction::Play, "Play"),
                (MenuButtonAction::Save, "Save"),
                (MenuButtonAction::Settings, "Settings"),
                (MenuButtonAction::Quit, "Quit"),
            ]
        },
        _ => {return;}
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
            children![(Text::new(button.1), button_text_style.clone())]
        ))
        .id();
        commands.entity(menu_layout).add_child(_button_id);
        _button_id
        })
    .collect();
    directional_nav_map.add_looping_edges(&button_entities, CompassOctant::South);
    info!("Menu window: {:#?}, Buttons: {:#?}", menu_window, button_entities);
    input_focus.set(button_entities[0]);
}

pub fn menu_navigation_action (
    input_focus_visible: Res<InputFocusVisible>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut menu_action_writer: EventWriter<ExecuteMenuActionEvent>,
    mut directional_navigation: DirectionalNavigation,
    query: Query<(Entity, &MenuButtonAction), With <Button>>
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
        for (entity, menu_button_action) in query.iter() {
            if input_focus.0 == Some(entity) && input_focus_visible.0 {
                info!("Executing {:#?}", menu_button_action);
                menu_action_writer.write(ExecuteMenuActionEvent(*menu_button_action));
            }
        }
    }
}

pub fn execute_menu_action (
    mut menu_action_events: EventReader<ExecuteMenuActionEvent>,
    mut my_config: ResMut<MyConfig>,
    settings_config: Res<MySettingsConfig>,
    mut game_state: ResMut<NextState<GameState>>,
    mut app_exit_events: EventWriter<AppExit>
) {
    for event in menu_action_events.read() {
        match event.0 {
            MenuButtonAction::Play => {
                game_state.set(GameState::Normal);
            }
            MenuButtonAction::Save => {
                info!("Saving game data...");
                my_config.save(&Path::new("../config/save_data.yaml"));
            }
            MenuButtonAction::Quit => {
                info!("Quitting game");
                app_exit_events.write(AppExit::Success);
            }
            MenuButtonAction::Settings => {
                info!("Saving current settings...");
                settings_config.save(&Path::new("../config/settings_data.yaml"));
            }
            MenuButtonAction::Load => {
                info!("Loading from file");
                *my_config = MyConfig::load(&Path::new("../config/save_data.yaml"));
                game_state.set(GameState::Teleporting);
            },
            MenuButtonAction::New => {}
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
    query: Query<Entity, With<Menu>>,
) {
    info!("Despawning Menu...");
    for entity in query.iter() {
        info!("Despawning {:#?}", entity);
        commands.entity(entity).despawn();
    }
}
