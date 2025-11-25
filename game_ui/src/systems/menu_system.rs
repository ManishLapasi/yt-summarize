use bevy::{
    app::AppExit,
    color::palettes::css::{CRIMSON, GREEN, WHITE},
    ecs::spawn::SpawnIter,
    prelude::*,
};
use game_common::utils::enums::{GameState, MenuState};
use crate::utils::enums::{MenuButtonAction, Menu};

pub fn menu_system(
    mut commands: Commands,
) {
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
    commands.spawn((
        Menu,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(CRIMSON.into()),
            Children::spawn(SpawnIter(
                [
                    (MenuButtonAction::Play, "Play"),
                    (MenuButtonAction::Settings, "Settings"),
                    (MenuButtonAction::Quit, "Quit"),
                ]
                .into_iter()
                .map(move |(action, text)| {
                    (
                        Button,
                        button_node.clone(),
                        BackgroundColor(WHITE.into()),
                        action,
                        children![(Text::new(text), button_text_style.clone())]
                    )
                })
            ))
        )]
    ));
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

pub fn despawn_menu_button(
    mut commands: Commands,
    query: Query<Entity, With<Menu>>,
) {
    println!("Despawning Menu Button...");
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
