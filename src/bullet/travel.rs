use crate::bullet::{BulletStats, Despawnable};
use bevy::prelude::*;
use std::time::Duration;

pub fn move_bullets(mut bullets: Query<(&mut Transform, &BulletStats, &BulletLifetime)>) {
    for (mut transform, stats, lifetime) in bullets.iter_mut() {
        let elapsed = lifetime.0.elapsed().as_secs_f32();
        let displacement = (stats.displacement)(elapsed) * stats.displacement_mult;

        let bullet_pos_z = if stats.entity_piercing { 14.0 } else { 15.0 };

        let new_pos = stats.base_pos
            + Vec3 {
                x: displacement * stats.angle.cos(),
                y: displacement * stats.angle.sin(),
                z: bullet_pos_z,
            };

        transform.translation = new_pos;
    }
}

#[derive(Component)]
pub struct BulletLifetime(Timer);

// Bullets can't be despawned until they're given a lifetime.
pub fn set_bullet_timer(
    mut commands: Commands,
    bullets: Query<(Entity, &BulletStats), (Without<BulletLifetime>, Without<Despawnable>)>,
) {
    for (entity, stats) in bullets.iter() {
        commands.entity(entity).insert((
            BulletLifetime(Timer::new(
                Duration::from_secs_f32(stats.lifetime),
                TimerMode::Once,
            )),
            Despawnable,
        ));
    }
}

pub fn despawn_timed_bullets(
    mut commands: Commands,
    mut bullets: Query<(Entity, &mut BulletLifetime), With<Despawnable>>,
    time: Res<Time>,
) {
    for (entity, mut timer) in bullets.iter_mut() {
        let time = if time.delta_secs() < 1.0 {
            time.delta_secs()
        } else {
            // 20 FPS
            0.05
        };
        timer.0.tick(Duration::from_secs_f32(time));

        if timer.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
