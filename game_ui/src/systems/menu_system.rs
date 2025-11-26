use bevy::{
    app::AppExit, color::palettes::css::{CRIMSON, GREEN, WHITE, BLUE}, ecs::spawn::SpawnIter, input_focus::{ directional_navigation::{DirectionalNavigation, DirectionalNavigationMap}, InputFocus, InputFocusVisible }, math::CompassOctant, prelude::*
};
use game_common::utils::enums::{GameState, MenuState};
use crate::utils::enums::{MenuButtonAction, Menu};

pub fn menu_system(
    mut commands: Commands,
    mut directional_nav_map: ResMut<DirectionalNavigationMap>,
    mut input_focus: ResMut<InputFocus>
) {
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
    let buttons: Vec<(MenuButtonAction, &'static str)> = vec![
        (MenuButtonAction::Play, "Play"),
        (MenuButtonAction::Settings, "Settings"),
        (MenuButtonAction::Quit, "Quit"),
    ];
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
    println!("Menu window: {:#?}, Buttons: {:#?}", menu_window, button_entities);
    input_focus.set(button_entities[0]);
}

pub fn menu_navigation_action (
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut directional_navigation: DirectionalNavigation
) {
    if keyboard_input.just_pressed(KeyCode::ArrowDown) {
        match directional_navigation.navigate(CompassOctant::South) {
            Ok(entity) => {
                println!("Navigated to {entity}")
            }
            Err(e) => {
                println!("Error navigating")
            }
        }
    } else if keyboard_input.just_pressed(KeyCode::ArrowUp)  {
        match directional_navigation.navigate(CompassOctant::North) {
            Ok(entity) => {
                println!("Navigated to {entity}")
            }
            Err(e) => {
                println!("Error navigating")
            }
        }
    }
}

pub fn menu_action (
    interaction_query: Query<
        (&Interaction, &MenuButtonAction),
        (Changed<Interaction>, With<Button>)
    >,
    mut menu_state: ResMut<NextState<MenuState>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut app_exit_events: EventWriter<AppExit>
) {
    for (interaction, menu_button_action) in &interaction_query {
        if *interaction == Interaction::Pressed {
            match menu_button_action {
                MenuButtonAction::Play => {
                    game_state.set(GameState::Normal);
                    menu_state.set(MenuState::Disabled);
                }
                MenuButtonAction::Quit => {
                    app_exit_events.write(AppExit::Success);
                }
                MenuButtonAction::Settings => {}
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
            //println!("Focused {:#?}!", entity);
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
    println!("Despawning Menu...");
    for entity in query.iter() {
        println!("Despawning {:#?}", entity);
        commands.entity(entity).despawn();
    }
}
