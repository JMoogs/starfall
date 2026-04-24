use super::{Boss, Enemy};
use crate::player::Player;
use bevy::prelude::*;

const ACTIVITY_DIST_FROM_PLAYER: f32 = 3000.0;
// Entities within a range of 2.5 screens can be considered active
// Prevents extra calculations for enemies far away
#[derive(Component)]
pub struct EntityActive;

pub fn add_active_entity(
    mut commands: Commands,
    entity_q: Query<(Entity, &Transform), (Or<(With<Enemy>, With<Boss>)>, Without<EntityActive>)>,
    player_q: Query<&Transform, With<Player>>,
) {
    if let Ok(player_transform) = player_q.single() {
        for (entity, enemy_transform) in entity_q.iter() {
            if (enemy_transform.translation.x - player_transform.translation.x).abs()
                < ACTIVITY_DIST_FROM_PLAYER
                && (enemy_transform.translation.y - player_transform.translation.y).abs()
                    < ACTIVITY_DIST_FROM_PLAYER
            {
                commands.entity(entity).insert(EntityActive);
            }
        }
    }
}

pub fn remove_active_entity(
    mut commands: Commands,
    entity_q: Query<(Entity, &Transform), (Or<(With<Enemy>, With<Boss>)>, With<EntityActive>)>,
    player_q: Query<&Transform, With<Player>>,
) {
    if let Ok(player_transform) = player_q.single() {
        for (entity, enemy_transform) in entity_q.iter() {
            if (enemy_transform.translation.x - player_transform.translation.x).abs()
                > ACTIVITY_DIST_FROM_PLAYER
                && (enemy_transform.translation.y - player_transform.translation.y).abs()
                    > ACTIVITY_DIST_FROM_PLAYER
            {
                commands.entity(entity).remove::<EntityActive>();
            }
        }
    }
}
