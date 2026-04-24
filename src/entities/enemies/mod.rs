pub mod aimers;
pub mod bandit;
pub mod crusader;
pub mod dashers;
pub mod predictors;
pub mod switch;

use bevy::prelude::*;

use crate::{
    entities::health,
    states::{pause::is_first_enter, GameState},
    stats,
};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                bandit::bandit_shoot,
                bandit::buff_bandit_shoot,
                crusader::crusader_shoot,
                aimers::aimer1_shoot,
                aimers::aimer2_shoot,
                dashers::dasher1_manager,
                dashers::dasher2_manager,
                predictors::predictor1_shoot,
                predictors::predictor2_shoot,
            )
                .run_if(in_state(GameState::Game)),
        )
        // Switches are manually placed
        .add_systems(
            OnEnter(GameState::Game),
            (
                switch::spawn_switch1,
                switch::spawn_switch2_1,
                switch::spawn_switch2_2,
            )
                .run_if(is_first_enter()),
        );
    }
}

#[derive(Bundle, Default)]
pub struct BasicEnemyBundle {
    height: stats::Height,
    width: stats::Width,
    health: health::Health,
    speed: stats::Speed,
}

#[allow(dead_code)]
impl BasicEnemyBundle {
    const fn with_height(mut self, height: f32) -> Self {
        self.height = stats::Height(height);
        self
    }

    const fn with_width(mut self, width: f32) -> Self {
        self.width = stats::Width(width);
        self
    }

    const fn with_health(mut self, health: f32) -> Self {
        self.health = health::Health::new(health);
        self
    }

    const fn with_speed(mut self, speed: f32) -> Self {
        self.speed = stats::Speed(speed);
        self
    }
}

pub trait HpHeight {
    // Most enemies have the same dimensions as the player, so the default implemention will cover most cases by simply adjusting the health bar down by the same amount.
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}
