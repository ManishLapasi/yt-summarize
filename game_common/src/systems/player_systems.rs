use bevy::{prelude::*, sprite::Anchor, math::UVec2};
use crate::components::character_component::CharacterTimer;
use crate::components::{character_component::Character, animation_state_component::AnimationState, player_component::Player};
use crate::configs::config::{MyConfig, MySettingsConfig};
use crate::configs::player_config::MyPlayerConfig;
use crate::utils::enums::{CharacterDirection, InventoryDisplay};

#[derive(Bundle)]
pub struct PlayerBundle {
    pub player: Player,
    pub character: Character,
    pub animation_state: AnimationState,
    pub timer: CharacterTimer,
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

    let initial_pos = Vec3::new(my_config.player_config.pos.0, my_config.player_config.pos.1, 10.0);

    commands.spawn( PlayerBundle {
        player: Player,
        character: crate::components::character_component::Character{
            movable: true,
            ..default()
        },
        animation_state: crate::components::animation_state_component::AnimationState::default(), 
        timer: crate::components::character_component::CharacterTimer::default(),
        sprite: Sprite {
            texture_atlas: Some(TextureAtlas { 
                layout: texture_atlas_layout_handle,
                index: 1
            }),
            anchor: Anchor::Center,
            image: asset_server.load(&my_config.sprite_config.sprite_path),
            ..default()
        },
        transform: Transform::from_translation(initial_pos),
        global_transform: GlobalTransform::default(),
        visibility: Visibility::Visible
    });
}

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    settings_config: Res<MySettingsConfig>,
    my_config: Res<MyConfig>,
    current_inventory_display: ResMut<State<InventoryDisplay>>,
    mut next_inventory_display: ResMut<NextState<InventoryDisplay>>,
    mut query: Query<(&mut Character,&mut CharacterTimer, &mut AnimationState), With<Player>>,
) {
    if query.is_empty() {
        info!("No player found");
        return;
    }
    let (mut player, mut character_timer, mut animation_state) = match query.single_mut() {
        Ok(x) => x,
        Err(e) => {
            info!("Error with query - {}", e);
            return;
        }
    };
    if !player.movable {return;}
    let mut delta_x = 0.0;
    let mut delta_y = 0.0;
    match keyboard_input.pressed(settings_config.controls_config.modifier) {
        true => player.is_sprinting = true,
        false => player.is_sprinting = false 
    }
    if keyboard_input.pressed(settings_config.controls_config.left) {
        delta_x -= 1.0;
        animation_state.current_facing_direction = CharacterDirection::Left;
    }
    if keyboard_input.pressed(settings_config.controls_config.right) {
        delta_x += 1.0;
        animation_state.current_facing_direction = CharacterDirection::Right;
    }
    if keyboard_input.pressed(settings_config.controls_config.down) {
        delta_y -= 1.0;
        animation_state.current_facing_direction = CharacterDirection::Down;
    }
    if keyboard_input.pressed(settings_config.controls_config.up) {
        delta_y += 1.0;
        animation_state.current_facing_direction = CharacterDirection::Up;
    }
    if keyboard_input.just_pressed(settings_config.controls_config.inventory) {
        info!("Toggling InventoryDisplay state from {:#?}", current_inventory_display.get());
        info!("Current Inventory:\n {:#?}", my_config.player_config.inventory);
        match current_inventory_display.get() {
            InventoryDisplay::Hidden => next_inventory_display.set(InventoryDisplay::Visible),
            InventoryDisplay::Visible => next_inventory_display.set(InventoryDisplay::Hidden)
        } 
    }
    animation_state.is_moving = delta_x != 0.0 || delta_y != 0.0;
    if !animation_state.is_moving {
        character_timer.timer.reset();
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
        info!("No player found");
        return;
    }
    let (player, mut animation_state, mut transform) = match query.single_mut() {
        Ok(x) => x,
        Err(e) => {
            info!("Error with query - {}", e);
            return;
        }
    };
    if !player.movable || !animation_state.is_moving {
        animation_state.current_frame_x = 1.0;
    } else {
        let movement_delta = match player.is_sprinting {
            true => crate::systems::character_systems::apply_character_movement(&animation_state.current_facing_direction, 2.0*player.speed, time.delta_secs()),
            false => crate::systems::character_systems::apply_character_movement(&animation_state.current_facing_direction, player.speed, time.delta_secs()),
        };
        transform.translation += movement_delta;
        my_config.player_config.pos = (my_config.player_config.pos.0 + movement_delta.x, my_config.player_config.pos.1 + movement_delta.y);
    }
}
