use crate::map::activity::TerrainActive;
use crate::player::Player;
use crate::stats;
use crate::stats::status::{Slowed, Speedy};
use crate::Collide;
use bevy::prelude::*;

// These two resources could be merged in the future.
#[derive(Resource)]
pub struct LastPlayerPos(pub Vec3);

impl Default for LastPlayerPos {
    fn default() -> Self {
        Self(Vec3::ZERO)
    }
}

#[derive(Resource)]
pub struct PlayerPos(pub Vec3);

impl Default for PlayerPos {
    fn default() -> Self {
        Self(Vec3::ZERO)
    }
}

#[derive(Resource, Default)]
pub struct PlayerSpeed(pub f32);

/// Axis-aligned bounding box collision side result.
#[derive(PartialEq)]
enum AabbCollision {
    Left,
    Right,
    Top,
    Bottom,
    Inside,
}

/// Returns the collision side if two AABBs overlap, otherwise `None`.
fn aabb_collision(
    pos_a: Vec3,
    size_a: Vec2,
    pos_b: Vec3,
    size_b: Vec2,
) -> Option<AabbCollision> {
    let a_min = Vec2::new(pos_a.x - size_a.x / 2.0, pos_a.y - size_a.y / 2.0);
    let a_max = Vec2::new(pos_a.x + size_a.x / 2.0, pos_a.y + size_a.y / 2.0);
    let b_min = Vec2::new(pos_b.x - size_b.x / 2.0, pos_b.y - size_b.y / 2.0);
    let b_max = Vec2::new(pos_b.x + size_b.x / 2.0, pos_b.y + size_b.y / 2.0);

    // No overlap
    if a_max.x <= b_min.x || a_min.x >= b_max.x || a_max.y <= b_min.y || a_min.y >= b_max.y {
        return None;
    }

    // Centre of A is inside B
    if pos_a.x > b_min.x && pos_a.x < b_max.x && pos_a.y > b_min.y && pos_a.y < b_max.y {
        return Some(AabbCollision::Inside);
    }

    let overlap_left = a_max.x - b_min.x;
    let overlap_right = b_max.x - a_min.x;
    let overlap_top = b_max.y - a_min.y;
    let overlap_bottom = a_max.y - b_min.y;

    let min_overlap = overlap_left.min(overlap_right).min(overlap_top).min(overlap_bottom);

    if min_overlap == overlap_left {
        Some(AabbCollision::Left)
    } else if min_overlap == overlap_right {
        Some(AabbCollision::Right)
    } else if min_overlap == overlap_top {
        Some(AabbCollision::Top)
    } else {
        Some(AabbCollision::Bottom)
    }
}

// Movement based on seconds since last frame (delta secs), to keep speed constant regardless of varying FPS.
// Note: With low enough FPS, a player may be able to teleport through a wall.
pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<
        (
            &mut Transform,
            &stats::Speed,
            &stats::Height,
            Option<&Speedy>,
            Option<&Slowed>,
        ),
        With<Player>,
    >,
    colliders_query: Query<
        (&Transform, &Collide),
        (Without<Player>, Without<Camera>, With<TerrainActive>),
    >,
    time: Res<Time>,
    mut last_pos: ResMut<LastPlayerPos>,
    mut current_pos: ResMut<PlayerPos>,
    mut res_speed: ResMut<PlayerSpeed>,
) {
    // Player may not exist
    if let Ok((mut player_transform, speed, height, speedy, slowed)) = player_query.single_mut()
    {
        // Store the last position and speed of the player (for predictive aiming).
        last_pos.0 = player_transform.translation;
        res_speed.0 = speed.0;

        let mut direction = Vec3::ZERO;
        // Movement works with both arrow keys and WASD.
        if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
            direction += Vec3::new(-1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD) {
            direction += Vec3::new(1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::ArrowUp) || keyboard_input.pressed(KeyCode::KeyW) {
            direction += Vec3::new(0.0, 1.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) || keyboard_input.pressed(KeyCode::KeyS) {
            direction += Vec3::new(0.0, -1.0, 0.0);
        }
        #[cfg(feature = "testing_utils")]
        if keyboard_input.pressed(KeyCode::Comma) {
            println!("{:?}", player_transform.translation);
        }

        direction = direction.normalize_or_zero();

        let dt = if time.delta_secs() < 1.0 {
            time.delta_secs()
        } else {
            // Clamp to 20 FPS equivalent to prevent huge jumps after tab-out
            0.05
        };

        let mut translate = match (speedy, slowed) {
            (Some(_), Some(_)) | (None, None) => direction * dt * speed.0,
            (Some(_), None) => direction * dt * speed.0 * 1.5,
            (None, Some(_)) => direction * dt * speed.0 * 0.6,
        };

        let player_size = Vec2 {
            x: height.0,
            y: height.0,
        };

        // Translation copy — used to restore sliding movement along walls.
        let trans_cop = translate;

        let mut collisions = Vec::new();
        for (trans, collide) in colliders_query.iter() {
            let terrain_size = Vec2 {
                x: collide.size,
                y: collide.size,
            };

            let collision = aabb_collision(
                player_transform.translation,
                player_size,
                trans.translation,
                terrain_size,
            );

            // Adjusting slightly the other way ensures a player doesn't get stuck at corners.
            match collision {
                None => continue,
                Some(AabbCollision::Left) => {
                    collisions.push(*trans);
                    if translate.x > 0.0 {
                        translate.x = 0.0;
                    }
                }
                Some(AabbCollision::Right) => {
                    collisions.push(*trans);
                    if translate.x < 0.0 {
                        translate.x = 0.0;
                    }
                }
                Some(AabbCollision::Top) => {
                    collisions.push(*trans);
                    if translate.y < 0.0 {
                        translate.y = 0.0;
                    }
                }
                Some(AabbCollision::Bottom) => {
                    collisions.push(*trans);
                    if translate.y > 0.0 {
                        translate.y = 0.0;
                    }
                }
                // Push the player out of a wall (should be extremely rare).
                Some(AabbCollision::Inside) => {
                    player_transform.translation = Vec3::ZERO;
                    player_transform.translation.x =
                        (trans.translation.x + (terrain_size.x / 2.0)) + (player_size.x / 2.0);
                    player_transform.translation.y =
                        (trans.translation.y - (terrain_size.y / 2.0)) - (player_size.y / 2.0);

                    break;
                }
            }
        }

        // Two simultaneous collisions means the player is wedged at a corner; restore the perpendicular axis.
        if collisions.len() == 2 {
            if (collisions[0].translation.x - collisions[1].translation.x).abs() < f32::EPSILON {
                // Vertical wall — restore vertical movement
                translate.y = trans_cop.y;
            } else {
                // Horizontal wall — restore horizontal movement
                translate.x = trans_cop.x;
            }
        }

        player_transform.translation += translate;
        current_pos.0 = player_transform.translation;
    }
}

pub fn keep_player_on_top(mut player_q: Query<&mut Transform, With<Player>>) {
    if let Ok(mut player) = player_q.single_mut() {
        player.translation.z = 500.0;
    }
}
