use bevy::prelude::*;
use crate::systems::{character_systems::{character_animation_system, character_movement_system}, player_systems::player_movement_system};

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            character_movement_system,
            character_animation_system,
            player_movement_system
        ));
    }
}

