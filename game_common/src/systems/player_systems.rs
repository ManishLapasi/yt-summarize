use bevy::{prelude::*, sprite::Anchor, math::UVec2};
use crate::components::{character_component::Character, animation_state_component::AnimationState, player_component::Player};
use crate::configs::config::MyConfig;
use crate::utils::enums::CharacterDirection;

#[derive(Bundle)]
pub struct PlayerBundle {
    pub player: Player,
    pub character: Character,
    pub animation_state: AnimationState,
    pub sprite: Sprite,
    pub transform: Transform,
    pub global_transform: GlobalTransform,
    pub visibility: Visibility
}

pub fn spawn_player(
    mut commands: Commands,
    mut texture_atlases_layouts: ResMut<Assets<TextureAtlasLayout>>,
    asset_server: Res<AssetServer>,
    my_config: Res<MyConfig>
) {

    let texture_atlas_layout = TextureAtlasLayout::from_grid(
        UVec2::new(my_config.sprite_config.sprite_width as u32, my_config.sprite_config.sprite_height as u32),
        3,
        4,
        None,
        None,
    );
    let texture_atlas_layout_handle = texture_atlases_layouts.add(texture_atlas_layout);

    let initial_pos = Vec3::new(my_config.player_config.pos.0, my_config.player_config.pos.1, 0.0);

    commands.spawn( PlayerBundle {
        player: Player,
        character: Character {
            movable: true,
            speed: 100.0,
            size: 32.0,
        },
        animation_state: AnimationState {
            timer: Timer::from_seconds(my_config.sprite_config.animation_frame_duration, TimerMode::Repeating),
            is_moving: false,
            current_frame_x: 1.0,
            current_facing_direction: CharacterDirection::Down,
        },
        sprite: Sprite {
            texture_atlas: Some(TextureAtlas { 
                layout: texture_atlas_layout_handle,
                index: 1
            }),
            anchor: Anchor::Center,
            image: asset_server.load("Male.png"),
            ..default()
        },
        transform: Transform::from_translation(initial_pos),
        global_transform: GlobalTransform::default(),
        visibility: Visibility::Visible
    });
}

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Character, &mut AnimationState), With<Player>>,
) {
    if query.is_empty() {
        println!("No player found");
        return;
    }
    let (player, mut animation_state) = match query.single_mut() {
        Ok(x) => x,
        Err(_) => {
            println!("Error with query");
            return;
        }
    };
    if !player.movable {return;}
    let mut delta_x = 0.0;
    let mut delta_y = 0.0;
    if keyboard_input.pressed(KeyCode::ArrowLeft) {
        delta_x -= 1.0;
        animation_state.current_facing_direction = CharacterDirection::Left;
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) {
        delta_x += 1.0;
        animation_state.current_facing_direction = CharacterDirection::Right;
    }
    if keyboard_input.pressed(KeyCode::ArrowDown) {
        delta_y -= 1.0;
        animation_state.current_facing_direction = CharacterDirection::Down;
    }
    if keyboard_input.pressed(KeyCode::ArrowUp) {
        delta_y += 1.0;
        animation_state.current_facing_direction = CharacterDirection::Up;
    }
    animation_state.is_moving = delta_x != 0.0 || delta_y != 0.0;
    if !animation_state.is_moving {
        animation_state.timer.reset();
    }
}

pub fn player_movement_system(
    mut query: Query<(
        &Character,
        &mut AnimationState,
        &mut Transform
    ), With<Player>>,
    mut my_config: ResMut<MyConfig>,
    time: Res<Time>
) {
    if query.is_empty() {
        println!("No player found");
        return;
    }
    let (player, mut animation_state, mut transform) = match query.single_mut() {
        Ok(x) => x,
        Err(_) => {
            println!("Error with query");
            return;
        }
    };
    if !player.movable || !animation_state.is_moving {
        animation_state.current_frame_x = 1.0;
    } else {
        let movement_delta = crate::systems::character_systems::apply_character_movement(&animation_state.current_facing_direction, player.speed, time.delta_secs());
        transform.translation += movement_delta;
        my_config.player_config.pos = (my_config.player_config.pos.0 + movement_delta.x, my_config.player_config.pos.1 + movement_delta.y);
    }
}
