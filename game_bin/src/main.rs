use bevy::{prelude::*, sprite::Anchor};
mod plugins; mod utils; mod components; mod configs;
use utils::helpers::load_from_file;
use plugins::{window_plugin::MyWindowPlugin, character_plugin::CharacterPlugin};
use components::{character_component::Character, animation_state_component::AnimationState, player_component::Player};
use configs::{player_config::PlayerConfig};
use anyhow::{Result as AnyhowResult, Context as AnyhowContext, Error as AnyhowError};

fn main() -> AnyhowResult<(), AnyhowError> {
    
    let mut app = App::new();
    let window = MyWindowPlugin::new(load_from_file(&"src/config/global.yaml".to_string()));
    let player_config = PlayerConfig::new(load_from_file(&"src/config/player.yaml".to_string())); 

    app
        .insert_resource(player_config)
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins(window)
        .add_plugins(CharacterPlugin)
        .add_systems(Startup, (
            setup_camera,
            spawn_generic_character,
        ))
        .add_systems(Update, (
            player_input_system,
        ))
        .run();
    
    Ok(())
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
    println!("Spawned 2D cam!");
}

fn spawn_generic_character(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases_layouts: ResMut<Assets<TextureAtlasLayout>>,
    character_sprite_config: Res<PlayerConfig>,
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
            frame_duration: character_sprite_config.animation_frame_duration,
            is_moving: false,
            current_frame_x: 1.0,
            current_frame_y: 0.0,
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

    println!("Generic character spawned, animating, and moving with CharacterPlugin!");

}

fn player_input_system(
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
        animation_state.current_frame_y = 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) {
        delta_x += 1.0;
        animation_state.current_frame_y = 2.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowDown) {
        delta_y -= 1.0;
        animation_state.current_frame_y = 3.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowUp) {
        delta_y += 1.0;
        animation_state.current_frame_y = 0.0;
    }
    animation_state.is_moving = delta_x != 0.0 || delta_y != 0.0;
    if !animation_state.is_moving {
        animation_state.current_frame_x = 1.0;
        animation_state.timer.reset();
    }
}


