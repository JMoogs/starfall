// All functions should be normalized to distance (NOT displacement) of 1 per second, which can then be scaled.

/// Shoots a bullet outwards. The bullet returns to player in 1 second.
pub fn boomerang(time: f32) -> f32 {
    -((1.0f32.mul_add(time, -0.5)).abs()) + 0.5
}

/// The bullet travels at constant speed in a single direction.
pub const fn const_velocity(time: f32) -> f32 {
    time
}

/// The bullet does not move at all.
pub const fn stationary(_: f32) -> f32 {
    0.0
}

/// The bullet accelerates, at a non-linear rate:  a = 90t^2
pub fn accelerating_1(time: f32) -> f32 {
    time.powi(4) / 120.0
}
