use crate::bullet::{playerbullet, BulletStats, Despawnable, EntitiesCollided};
use crate::entities::{
    activity::EntityActive, enemy_shooting::EnemyBullet, health::Health, Boss, Enemy,
};
use crate::map::activity::TerrainActive;
use crate::player::{self, Player};
use crate::stats::{
    self,
    status::{Damaging, Invulnerable},
};
use bevy::prelude::*;

// An enemy bullet hits a player
// All bullets that hit a player despawn as there is nothing to pierce through to.
pub fn enemy_bullet_collision(
    mut commands: Commands,
    mut enemy_bullets: Query<
        (Entity, &Transform, &BulletStats),
        (With<EnemyBullet>, With<Despawnable>),
    >,
    mut player: Query<
        (
            &Transform,
            &mut Health,
            &stats::Height,
            Option<&Invulnerable>,
        ),
        With<Player>,
    >,
) {
    if let Ok((player_transform, mut hp, height, invuln)) = player.single_mut() {
        for (b_entity, transform, stats) in enemy_bullets.iter_mut() {
            // PIERCING BULLETS ARE USED AS MARKERS ONLY
            if stats.entity_piercing {
                continue;
            }
            let max_len_1 = stats.height.mul_add(stats.height, stats.width.powi(2));
            let max_len_2 = height.0.powi(2) * 2.0;

            let bullet_vec2 = Vec2 {
                x: transform.translation.x,
                y: transform.translation.y,
            };
            let rect_vec2 = Vec2 {
                x: player_transform.translation.x,
                y: player_transform.translation.y,
            };

            if (bullet_vec2).distance_squared(rect_vec2) > max_len_1 + max_len_2 {
                continue;
            }

            let collided = check_two_rect_collision(
                &get_bullet_rect(transform, stats),
                &Rect {
                    midpoint: Vec2 {
                        x: player_transform.translation.x,
                        y: player_transform.translation.y,
                    },
                    height: height.0,
                    // Characters are square
                    width: height.0,
                    rotation: 0.0,
                },
            );

            if collided {
                // Could be changed if defense / evasion or similar is implemented
                if invuln.is_none() {
                    hp.current -= stats.damage;
                }

                commands.entity(b_entity).despawn();
            }
        }
    }
}

// A player bullet hits an enemy
pub fn player_bullet_collision(
    mut commands: Commands,
    damaging_q: Query<Option<&Damaging>, With<Player>>,
    mut player_bullets: Query<
        (Entity, &Transform, &BulletStats, &mut EntitiesCollided),
        (With<playerbullet::PlayerBullet>, With<Despawnable>),
    >,
    mut enemies: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &stats::Width,
            &stats::Height,
            Option<&Invulnerable>,
        ),
        (With<EntityActive>, Or<(With<Enemy>, With<Boss>)>),
    >,
) {
    for (e_entity, e_transform, mut health, width, height, invuln) in enemies.iter_mut() {
        for (b_entity, transform, stats, mut collisions) in player_bullets.iter_mut() {
            let max_len_1 = stats.height.mul_add(stats.height, stats.width.powi(2));
            let max_len_2 = width.0.mul_add(width.0, height.0.powi(2));

            let bullet_vec2 = Vec2 {
                x: transform.translation.x,
                y: transform.translation.y,
            };
            let rect_vec2 = Vec2 {
                x: e_transform.translation.x,
                y: e_transform.translation.y,
            };

            if (bullet_vec2).distance_squared(rect_vec2) > max_len_1 + max_len_2 {
                continue;
            }

            let collided = check_two_rect_collision(
                // The bullet
                &get_bullet_rect(transform, stats),
                &Rect {
                    midpoint: Vec2 {
                        x: e_transform.translation.x,
                        y: e_transform.translation.y,
                    },
                    height: height.0,
                    width: width.0,
                    rotation: 0.0,
                },
            );

            if collided {
                // Prevent colliding with the same entity multiple times in one shot.
                let not_collided = collisions.0.insert(e_entity);

                if not_collided {
                    if invuln.is_none() {
                        let damage_check = damaging_q.single().unwrap();
                        if damage_check.is_some() {
                            health.current -= stats.damage * 1.5;
                        } else {
                            health.current -= stats.damage;
                        }
                    }

                    if !stats.entity_piercing {
                        commands.entity(b_entity).despawn();
                    }
                }
            }
        }
    }
}

pub fn despawn_terrain_collide(
    mut commands: Commands,
    bullets: Query<(Entity, &Transform, &BulletStats), With<Despawnable>>,
    colliders_query: Query<
        (&Transform, &crate::Collide),
        (Without<player::Player>, With<TerrainActive>),
    >,
) {
    'outer: for (entity, transform, stats) in bullets.iter() {
        for (c_transform, collide) in colliders_query.iter() {
            // Possibly a more efficient way of doing this using a component
            if !stats.terrain_collision {
                // No calculations for the current bullet
                continue 'outer;
            }

            let max_len_1 = collide.size.powi(2) * 2.0;
            // let max_len_2 = stats.width.powi(2) + stats.height.powi(2);
            let max_len_2 = stats.height.mul_add(stats.height, stats.width.powi(2));

            let bullet_vec2 = Vec2 {
                x: transform.translation.x,
                y: transform.translation.y,
            };
            let rect_vec2 = Vec2 {
                x: c_transform.translation.x,
                y: c_transform.translation.y,
            };

            if (bullet_vec2).distance_squared(rect_vec2) > max_len_1 + max_len_2 {
                continue;
            }

            let collided = check_two_rect_collision(
                // The bullet
                &get_bullet_rect(transform, stats),
                &Rect {
                    midpoint: rect_vec2,
                    height: collide.size,
                    width: collide.size,
                    rotation: 0.0,
                },
            );

            if collided {
                commands.entity(entity).despawn();
                continue 'outer;
            }
        }
    }
}

const fn get_bullet_rect(transform: &Transform, stats: &BulletStats) -> Rect {
    Rect {
        midpoint: Vec2 {
            x: transform.translation.x,
            y: transform.translation.y,
        },
        height: stats.height,
        width: stats.width,
        rotation: stats.angle,
    }
}
//
// This is probably the hardest part of the game tbh
// Used for any rectangular bullet intersecting with a rectangular entity i.e. an enemy or terrain
// Using hyperplane seperation theorem:
// For each edge in both polygons:
//  1) Find the axis perpendicular to the edge
//  2) Project both polygons on that axis
//  3) If these projections don't overlap, the polygons don't intersect
//  - That is: Every projection will overlap if the polygons intersect
//

//
struct Rect {
    midpoint: Vec2,
    height: f32, // Top to bottom at 0 rad rotation
    width: f32,  // Left to right at 0 rad rotation
    rotation: f32,
}

struct RectPoints {
    top_left: Vec2,
    top_right: Vec2,
    bottom_left: Vec2,
    bottom_right: Vec2,
}

fn check_two_rect_collision(rect1: &Rect, rect2: &Rect) -> bool {
    let rect1_corners = find_rect_corners(rect1);
    let rect2_corners = find_rect_corners(rect2);

    let mut perp_vecs = Vec::with_capacity(4);

    let rect1_vecs = find_rect_edge_vectors(&rect1_corners);
    let rect2_vecs = find_rect_edge_vectors(&rect2_corners);

    perp_vecs.push(find_perp_vector(rect1_vecs.0));
    perp_vecs.push(find_perp_vector(rect1_vecs.1));
    perp_vecs.push(find_perp_vector(rect2_vecs.0));
    perp_vecs.push(find_perp_vector(rect2_vecs.1));

    for perp in perp_vecs {
        let minmax_a = project_rect_to_axis(perp, &rect1_corners);
        let minmax_b = project_rect_to_axis(perp, &rect2_corners);

        if calc_projection_dist(minmax_a, minmax_b) > 0.0 {
            return false;
        }
        continue;
    }
    true
}

fn find_rect_edge_vectors(rect_p: &RectPoints) -> (Vec2, Vec2) {
    // Rectangles have parallel opposite sides so only two edges need to be found.

    (
        rect_p.top_left - rect_p.bottom_left,
        rect_p.top_left - rect_p.top_right,
    )
}

fn find_perp_vector(vec: Vec2) -> Vec2 {
    Vec2 {
        x: -vec.y,
        y: vec.x,
    }
    .normalize()
}

fn find_rect_corners(rect: &Rect) -> RectPoints {
    let half_width = rect.width / 2.0;
    let half_height = rect.height / 2.0;
    // This is SHOULD be correct but it may not be.
    let to_top_right = Vec2 {
        x: half_width.mul_add(rect.rotation.cos(), -half_height * rect.rotation.sin()),
        y: half_width.mul_add(rect.rotation.sin(), half_height * rect.rotation.cos()),
    };
    let to_bottom_right = Vec2 {
        x: half_width.mul_add(rect.rotation.cos(), half_height * rect.rotation.sin()),
        y: half_width.mul_add(rect.rotation.sin(), -half_height * rect.rotation.cos()),
    };

    let top_left = rect.midpoint - to_bottom_right;
    let top_right = rect.midpoint + to_top_right;
    let bottom_left = rect.midpoint - to_top_right;
    let bottom_right = rect.midpoint + to_bottom_right;

    RectPoints {
        top_left,
        top_right,
        bottom_left,
        bottom_right,
    }
}

fn project_rect_to_axis(axis: Vec2, rect_p: &RectPoints) -> (f32, f32) {
    let mut dot_product = axis.dot(rect_p.top_left);
    let mut min = dot_product;
    let mut max = dot_product;

    let others = vec![rect_p.top_right, rect_p.bottom_left, rect_p.bottom_right];

    for v in others {
        dot_product = axis.dot(v);
        if dot_product < min {
            min = dot_product;
        } else if dot_product > max {
            max = dot_product;
        }
    }

    (min, max)
}

// Overlap leads to negative return value
fn calc_projection_dist(points1: (f32, f32), points2: (f32, f32)) -> f32 {
    // Min1 to min2
    if points1.0 < points2.0 {
        // Min2 - max1
        points2.0 - points1.1
    } else {
        // Min1 - max2
        points1.0 - points2.1
    }
}
// -------------------------------------------------------------------------------------------------------------
