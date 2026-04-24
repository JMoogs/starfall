use crate::constants::TILE_SIZE;
use crate::player::Player;
use crate::Collide;
use bevy::prelude::*;

const ACTIVITY_DIST_FROM_PLAYER_TERRAIN: f32 = TILE_SIZE * 20.0;
// Prevents extra calculations for terrain far away
#[derive(Component)]
pub struct TerrainActive;

// Add the active terrain component to any terrain close enough to the player.
pub fn add_active_terrain(
    mut commands: Commands,
    // Only terrain that isn't active needs to be checked, and it only matters at all if the terrain has collision.
    terrain_q: Query<(Entity, &Transform), (Without<TerrainActive>, With<Collide>)>,
    player_q: Query<&Transform, With<Player>>,
) {
    if let Ok(player_transform) = player_q.single() {
        for (entity, terrain_transform) in terrain_q.iter() {
            // Check both x and y coordinates are satisfied.
            if (terrain_transform.translation.x - player_transform.translation.x).abs()
                < ACTIVITY_DIST_FROM_PLAYER_TERRAIN
                && (terrain_transform.translation.y - player_transform.translation.y).abs()
                    < ACTIVITY_DIST_FROM_PLAYER_TERRAIN
            {
                commands.entity(entity).insert(TerrainActive);
            }
        }
    }
}

// Remove the active terrain component from any terrain far enough from the player.
pub fn remove_active_terrain(
    mut commands: Commands,
    terrain_q: Query<(Entity, &Transform), (With<TerrainActive>, With<Collide>)>,
    player_q: Query<&Transform, With<Player>>,
) {
    if let Ok(player_transform) = player_q.single() {
        for (entity, terrain_transform) in terrain_q.iter() {
            if (terrain_transform.translation.x - player_transform.translation.x).abs()
                > ACTIVITY_DIST_FROM_PLAYER_TERRAIN
                && (terrain_transform.translation.y - player_transform.translation.y).abs()
                    > ACTIVITY_DIST_FROM_PLAYER_TERRAIN
            {
                commands.entity(entity).remove::<TerrainActive>();
            }
        }
    }
}
