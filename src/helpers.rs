use bevy::prelude::*;

/// Converts a Vec3 into a Vec2.
///
/// The Z component is ignored.
#[inline(always)]
pub const fn to_vec2(vec: Vec3) -> Vec2 {
    Vec2 { x: vec.x, y: vec.y }
}

/// Converts a Vec2 into a Vec3.
///
/// The Z component is set to 0.
#[inline(always)]
pub const fn to_vec3(vec: Vec2) -> Vec3 {
    Vec3 {
        x: vec.x,
        y: vec.y,
        z: 0.0,
    }
}

/// Calculates the squared distance between two vectors.
///
/// This function ignores the Z component as it is not required in a 2D implementation, other than for layering.
pub fn calc_dist_squared(vec1: Vec3, vec2: Vec3) -> f32 {
    let vec1_2 = to_vec2(vec1);
    let vec2_2 = to_vec2(vec2);

    vec1_2.distance_squared(vec2_2)
}
