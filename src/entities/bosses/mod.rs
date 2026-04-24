use crate::{
    entities::bosses::{
        boss1::{dasher_spawn_manager, directed_shot_manager, tentacle_manager},
        boss2::{b2_phase_1_manager, b2_phase_2_manager, b2_phase_3_manager},
        boss3::{b3_downwards_shots, b3_ground_shots, b3_hp_drainer},
        boss4::{
            b4_phase_1_manager, b4_phase_2_manager, b4_phase_3_manager, b4_phase_4_manager,
            b4_phase_5_manager,
        },
    },
    states::{pause::is_first_enter, GameState},
    stats::{self, Height, Speed, Width},
};
use bevy::prelude::*;

pub mod boss1;
pub mod boss2;
pub mod boss3;
pub mod boss4;

use super::health::{self, Health};

pub struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Game),
            (
                boss1::spawn_boss1,
                boss2::spawn_boss2,
                boss3::spawn_boss3,
                boss4::spawn_boss4,
            )
                .run_if(is_first_enter()),
        )
        .add_systems(
            Update,
            (
                directed_shot_manager,
                tentacle_manager,
                dasher_spawn_manager,
                b2_phase_1_manager,
                b2_phase_2_manager,
                b2_phase_3_manager,
                b3_hp_drainer,
                b3_downwards_shots,
                b3_ground_shots,
                b4_phase_1_manager,
                b4_phase_2_manager,
                b4_phase_3_manager,
                b4_phase_4_manager,
                b4_phase_5_manager,
            )
                .run_if(in_state(GameState::Game)),
        );
    }
}

#[derive(Bundle)]
pub struct BasicBossBundle {
    height: stats::Height,
    width: stats::Width,
    health: health::Health,
    speed: stats::Speed,
}

impl Default for BasicBossBundle {
    fn default() -> Self {
        Self {
            height: Height(Height::DEFAULT_F32 * 2.0),
            width: Width(Width::DEFAULT_F32 * 2.0),
            health: Health::new(20_000.0),
            speed: Speed::default(),
        }
    }
}

#[allow(dead_code)]
impl BasicBossBundle {
    // Consumes a BossBundle and returns a bundle with the same other stats but a different amount of HP
    const fn with_health(mut self, health: f32) -> Self {
        self.health = Health::new(health);
        self
    }

    // Consumes a BossBundle and returns a bundle with the same other stats but a different amount of HP
    const fn with_speed(mut self, speed: f32) -> Self {
        self.speed = stats::Speed(speed);
        self
    }
}
