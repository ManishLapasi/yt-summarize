use bevy::{prelude::*, sprite::Anchor};
use crate::components::{character_component::Character, animation_state_component::AnimationState, player_component::Player};
use crate::configs::sprite_config::SpriteConfig;
use crate::utils::enums::CharacterDirection;

pub fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases_layouts: ResMut<Assets<TextureAtlasLayout>>,
    character_sprite_config: Res<SpriteConfig>,
) {

    let texture_handle = asset_server.load(&character_sprite_config.sprite_path);
    let texture_atlas_layout = TextureAtlasLayout::from_grid(
        Vec2::new(character_sprite_config.sprite_width, character_sprite_config.sprite_height),
        3,
        4,
        None,
        None,
    );
    let texture_atlas_layout_handle = texture_atlases_layouts.add(texture_atlas_layout);

    let initial_pos = Vec3::new(0.0, 0.0, 0.0);

    commands.spawn((
        Player,
        Character {
            movable: true,
            speed: 100.0,
            size: 32.0,
        },
        AnimationState {
            timer: Timer::from_seconds(character_sprite_config.animation_frame_duration, TimerMode::Repeating),
            is_moving: false,
            current_frame_x: 1.0,
            current_facing_direction: CharacterDirection::Down,
        },
        SpriteSheetBundle {
            texture: texture_handle,
            atlas: TextureAtlas {
                index: 1,
                layout: texture_atlas_layout_handle,
            },
            sprite: Sprite {
                anchor: Anchor::Center,
                ..default()
            },
            transform: Transform::from_translation(initial_pos),
            ..default()
        },
    ));
}

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Character, &mut AnimationState), With<Player>>,
) {
    if query.is_empty() {
        println!("No player found");
        return;
    }
    let (character, mut animation_state) = query.single_mut();
    if !character.movable {return;}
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

