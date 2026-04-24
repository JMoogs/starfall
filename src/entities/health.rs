use crate::{constants::HP_BAR_WIDTH, player::Player, stats::HealthRegen};

use super::{activity::EntityActive, Enemy};
use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub const fn new(val: f32) -> Self {
        Self {
            current: val,
            max: val,
        }
    }

    pub fn get_percent(self) -> f32 {
        self.current / self.max
    }
}

#[derive(Component)]
pub struct HPBarChange;

#[derive(Component)]
pub struct HPBarFull;

impl Default for Health {
    fn default() -> Self {
        Self {
            current: 1000.0,
            max: 1000.0,
        }
    }
}

/// Despawns dead normal enemies.
pub fn despawn_dead_enemies(
    mut commands: Commands,
    enemies: Query<(Entity, &Health), (With<Enemy>, With<EntityActive>)>,
) {
    for (entity, health) in enemies.iter() {
        if health.current <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Updates all visible health bars to reflect current HP values.
pub fn update_health_bars(
    health_haver_q: Query<&Health, (Changed<Health>, Or<(With<Player>, With<EntityActive>)>)>,
    hp_bar_full_q: Query<&ChildOf, With<HPBarFull>>,
    mut hp_bar_update_q: Query<(&ChildOf, &mut Transform), With<HPBarChange>>,
) {
    for (child_of, mut transform) in hp_bar_update_q.iter_mut() {
        // Walk up two levels: HPBarChange → HPBarFull → entity with Health
        let Ok(mid_child_of) = hp_bar_full_q.get(child_of.parent()) else {
            continue;
        };
        let Ok(health) = health_haver_q.get(mid_child_of.parent()) else {
            continue;
        };

        let scale = health.current / health.max;
        transform.scale.x = scale;

        // Shift left so the bar empties from the right side.
        let shift = -((HP_BAR_WIDTH / 2.0) * (1.0 - scale));
        transform.translation.x = shift;
    }
}

pub fn apply_hp_regen(
    time: Res<Time>,
    mut regen_q: Query<(&mut Health, &HealthRegen), Or<(With<EntityActive>, With<Player>)>>,
) {
    for (mut hp, regen) in regen_q.iter_mut() {
        hp.current += regen.0 * time.delta_secs();
        if hp.current > hp.max {
            hp.current = hp.max;
        }
    }
}
