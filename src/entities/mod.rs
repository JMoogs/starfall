pub mod activity;
pub mod behaviour;
pub mod bosses;
pub mod collision;
pub mod enemies;
pub mod enemy_shooting;
pub mod health;
pub mod spawn;

use crate::states::GameState;
use bevy::prelude::*;

pub struct EntityPlugin;

impl Plugin for EntityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                activity::add_active_entity,
                activity::remove_active_entity,
                health::despawn_dead_enemies,
                health::update_health_bars,
                health::apply_hp_regen,
                behaviour::enemy_chase,
                behaviour::enemy_abs_movement,
                behaviour::enemy_rel_movement,
                behaviour::trigger_manager,
            )
                .run_if(in_state(GameState::Game)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Boss;

// Three types of entities with health:
// 1) The player
// 2) Normal enemies (inlcuding destroyable walls etc)
// 3) Bosses (may have death animations or do something on death)
