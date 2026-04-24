#![allow(dead_code)]

use crate::entities::activity::EntityActive;
use crate::entities::collision::EntityCollide;
use crate::helpers::calc_dist_squared;
use crate::helpers::to_vec2;
use crate::map::activity::TerrainActive;
use crate::player::movement::PlayerPos;
use crate::player::Player;
use crate::stats;
use crate::Collide;
use bevy::prelude::*;

use super::Boss;
use super::Enemy;

// Four types of possible movement
// 1) Stationary
// 2) Movement to an absolute position
// 3) Movement to a relative position
// 4) Movement to a player

// Collision logic is only implemented for chasing movement as of current.
// Stationary is the absence of a movement component

// WARNING:
// Having more than one movement component is UB

#[derive(Component)]
pub struct AbsMovement(pub Vec2);

pub fn enemy_abs_movement(
    mut enemy_query: Query<(&mut Transform, &stats::Speed, &AbsMovement), With<EntityActive>>,
    time: Res<Time>,
) {
    for (mut e_transform, e_speed, dest) in enemy_query.iter_mut() {
        let trans_vec2 = Vec2 {
            x: e_transform.translation.x,
            y: e_transform.translation.y,
        };
        let dist = dest.0 - trans_vec2;

        if dist.length_squared() > 25.0 {
            let norm = dist.normalize();
            e_transform.translation += Vec3 {
                x: norm.x,
                y: norm.y,
                z: 0.0,
            } * e_speed.0
                * time.delta_secs();
        }
    }
}

// UNTESTED
#[derive(Component)]
pub struct RelMovement(pub Vec2);

pub fn enemy_rel_movement(
    mut enemy_query: Query<(&mut Transform, &stats::Speed, &mut RelMovement), With<EntityActive>>,
    time: Res<Time>,
) {
    for (mut e_transform, e_speed, mut dest) in enemy_query.iter_mut() {
        let trans_vec2 = Vec2 {
            x: e_transform.translation.x,
            y: e_transform.translation.y,
        };
        let dist = dest.0 - trans_vec2;

        if dist.length_squared() > 25.0 {
            let norm = dist.normalize();
            let move_amount = norm * e_speed.0 * time.delta_secs();
            dest.0 -= move_amount;
            e_transform.translation += Vec3 {
                x: move_amount.x,
                y: move_amount.y,
                z: 0.0,
            };
        }
    }
}

#[derive(Component)]
pub struct Chase {
    pub max_chase_dist: f32,
}

// Logic for enemies that run directly the player, i.e. they have the component Chase
pub fn enemy_chase(
    mut enemy_query: Query<
        (
            &mut Transform,
            &stats::Speed,
            &stats::Height,
            &stats::Width,
            &Chase,
            Option<&EntityCollide>,
        ),
        (With<Triggered>, With<EntityActive>, Without<Player>),
    >,
    player_pos: Res<PlayerPos>,
    time: Res<Time>,
    colliders_query: Query<(&Transform, &Collide), (With<TerrainActive>, Without<EntityActive>)>,
) {
    for (mut e_transform, e_speed, e_height, e_width, chase, e_has_collision) in
        enemy_query.iter_mut()
    {
        // Translate enemy to position
        let enemy_pos = e_transform.translation;
        let enemy_pos_v2 = to_vec2(enemy_pos);

        let player_pos_v2 = to_vec2(player_pos.0);

        // Skip enemies further than max chase distance
        if enemy_pos_v2.distance_squared(player_pos_v2) > chase.max_chase_dist.powi(2) {
            continue;
        }

        let e_half_height = e_height.0 / 2.0;
        let e_half_width = e_width.0 / 2.0;

        let dist_v2 = player_pos_v2 - enemy_pos_v2;

        // Fix position upon entering a wall, if the enemy has collision
        // Also fix the enemy blinking through the wall in case of low frames (namely tabbing out)
        if e_has_collision.is_some() {
            let intended_pos = if dist_v2.length_squared() > 25.0 {
                let dist_v2 = dist_v2.normalize();

                let time = if time.delta_secs() < 1.0 {
                    time.delta_secs()
                } else {
                    // 20 FPS
                    0.05
                };
                enemy_pos_v2 + (dist_v2 * time * e_speed.0)
            } else {
                enemy_pos_v2
            };

            e_transform.translation.x = intended_pos.x;
            e_transform.translation.y = intended_pos.y;

            for (t_transform, collide) in colliders_query.iter() {
                let terrain_half_size = collide.size / 2.0;
                let min_diff_y = e_half_height + terrain_half_size;
                let min_diff_x = e_half_width + terrain_half_size;

                let new_diff = intended_pos
                    - Vec2 {
                        x: t_transform.translation.x,
                        y: t_transform.translation.y,
                    };

                // Find direction to transform
                let obj_left = new_diff.x > 0.0;
                let obj_below = new_diff.y > 0.0;

                if new_diff.x.abs() < min_diff_x && new_diff.y.abs() < min_diff_y {
                    if new_diff.x.abs() > new_diff.y.abs() {
                        e_transform.translation.x = if obj_left {
                            t_transform.translation.x + min_diff_x
                        } else {
                            t_transform.translation.x - min_diff_x
                        };
                    } else {
                        e_transform.translation.y = if obj_below {
                            t_transform.translation.y + min_diff_y
                        } else {
                            t_transform.translation.y - min_diff_y
                        };
                    }
                }
            }
        } else if dist_v2.length_squared() > 25.0 {
            let dist = dist_v2.normalize_or_zero();
            let time = if time.delta_secs() < 1.0 {
                time.delta_secs()
            } else {
                // 20 FPS
                0.05
            };

            let trans = dist * time * e_speed.0;
            e_transform.translation += Vec3 {
                x: trans.x,
                y: trans.y,
                z: 0.0,
            };
        }
    }
}

#[derive(Component)]
pub struct Triggered;

#[derive(Component)]
pub struct Triggerable(pub f32);

pub fn trigger_manager(
    mut commands: Commands,
    enemies_q: Query<
        (Entity, &Transform, &Triggerable),
        (With<EntityActive>, Or<(With<Boss>, With<Enemy>)>),
    >,
    p_pos: Res<PlayerPos>,
) {
    for (entity, transform, trigger_range) in enemies_q.iter() {
        if calc_dist_squared(p_pos.0, transform.translation) < trigger_range.0.powi(2) {
            commands.entity(entity).insert(Triggered);
            commands.entity(entity).remove::<Triggerable>();
        }
    }
}
