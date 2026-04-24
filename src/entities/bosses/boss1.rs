// Boss 1:
// 	100 -> 80
// 		Tentacles (with changing dir)
// 	80 -> 60
// 		Tentacles
// 		Shoots aimed shots
// 	60 -> 40
// 		Tentacles
// 		Shoots aimed + predictive shots randomly
// 	40 -> 20
// 		Tentacles
// 		Shoots aimed + predictive shots randomly
// 		Tentacles speed up and slow down
// 	20 -> 0
// 		Tentacles
// 		Shoots aimed + predictive shots randomly
// 		Tentacles speed up and slow down
// 		Spawns L1 Dashers

use std::f32::consts::TAU;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        behaviour::{Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{dashers::spawn_dasher1, HpHeight},
        enemy_shooting::{
            shoot_enemy_bullet_aimed_mult, shoot_enemy_bullet_fixed_mult,
            shoot_enemy_bullet_predictive_mult,
        },
        health::Health,
        spawn::spawn_enemy,
    },
    player::movement::{LastPlayerPos, PlayerPos, PlayerSpeed},
};
use bevy::prelude::*;
use rand::{self, Rng};

use super::BasicBossBundle;
// 19 tiles high
// 21 tiles wide

pub fn spawn_boss1(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/bosses/boss1.png"),
        Boss1Bundle::default(),
        Transform::from_xyz(TILE_SIZE * 80.0, TILE_SIZE * 96.5, 200.0),
    );
}

#[derive(Component)]
pub struct Boss1ID;

#[derive(Bundle)]
pub struct Boss1Bundle {
    basic: BasicBossBundle,
    collision: EntityCollide,
    id: Boss1ID,
    triggerable: Triggerable,
    directed_timer: BossDirectedTimer,
    tentacles: TentacleData,
    spawn_timer: SpawnTimer,
}

impl Default for Boss1Bundle {
    fn default() -> Self {
        Self {
            basic: BasicBossBundle::default().with_health(50_000.0),
            collision: EntityCollide,
            id: Boss1ID,
            triggerable: Triggerable(TILE_SIZE * 9.0),
            directed_timer: BossDirectedTimer(Timer::from_seconds(1.75, TimerMode::Once)),
            tentacles: TentacleData {
                current_speed: 0.1,
                speed_timer: Timer::from_seconds(2.5, TimerMode::Once),
                shoot_timer: Timer::from_seconds(0.05, TimerMode::Once),
                direction: true,
                current_angle: 0.0,
            },
            spawn_timer: SpawnTimer(Timer::from_seconds(1.5, TimerMode::Once)),
        }
    }
}

impl HpHeight for Boss1Bundle {
    fn get_hp_y_offset() -> f32 {
        -88.4
    }
}

#[derive(Component)]
pub struct BossDirectedTimer(Timer);

const BOSS1_DIRECTED_WEP: BulletStats = BulletStats {
    damage: 200.0,
    fire_rate: 0.3,
    lifetime: 1.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 9.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub fn directed_shot_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (&Health, &mut BossDirectedTimer, &Transform),
        (With<Boss1ID>, With<Triggered>),
    >,
    time: Res<Time>,
    player_pos: Res<PlayerPos>,
    last_player_pos: Res<LastPlayerPos>,
    player_speed: Res<PlayerSpeed>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((boss_health, mut shot_timer, enemy_pos)) = boss_q.single_mut() {
        shot_timer.0.tick(time.delta());

        let perc = boss_health.get_percent();

        if shot_timer.0.is_finished() {
            if perc < 0.6 && rand::random::<bool>() {
                shoot_enemy_bullet_predictive_mult(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/default.png"),
                    BOSS1_DIRECTED_WEP,
                    player_pos.0,
                    enemy_pos.translation,
                    last_player_pos.0,
                    1.0,
                    player_speed.0,
                    3,
                    std::f32::consts::FRAC_PI_3,
                );
                shot_timer.0.reset();
            } else if perc < 0.8 {
                shoot_enemy_bullet_aimed_mult(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/default.png"),
                    BOSS1_DIRECTED_WEP,
                    player_pos.0,
                    enemy_pos.translation,
                    3,
                    std::f32::consts::FRAC_PI_3,
                );
                shot_timer.0.reset();
            } else {
                return;
            }
        }
    }
}

const BOSS1_TENTACLE_WEP: BulletStats = BulletStats {
    damage: 200.0,
    fire_rate: 1.0,
    lifetime: 5.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 5.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

#[derive(Component)]
pub struct TentacleData {
    current_speed: f32, // Angle per second
    speed_timer: Timer,
    shoot_timer: Timer,
    direction: bool,
    current_angle: f32,
}

impl TentacleData {
    fn correct_angle(&mut self) {
        if self.current_angle > TAU {
            self.current_angle %= TAU;
        }
        if self.current_angle < -TAU {
            self.current_angle = -(self.current_angle.abs() % TAU);
        }
    }
}

pub fn tentacle_manager(
    mut commands: Commands,
    mut boss_q: Query<(&Health, &mut TentacleData, &Transform), (With<Boss1ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((boss_health, mut tentacle_data, enemy_pos)) = boss_q.single_mut() {
        tentacle_data.speed_timer.tick(time.delta());
        tentacle_data.shoot_timer.tick(time.delta());

        // Change the direction
        let rand_num: u16 = rand::thread_rng().gen_range(0..1500);
        if rand_num == 0 {
            tentacle_data.direction = !tentacle_data.direction;
        }

        // Change the angle
        tentacle_data.current_angle = if tentacle_data.direction {
            tentacle_data
                .current_speed
                .mul_add(time.delta_secs() * TAU, tentacle_data.current_angle)
        } else {
            tentacle_data
                .current_speed
                .mul_add(time.delta_secs() * -TAU, tentacle_data.current_angle)
        };
        tentacle_data.correct_angle();

        let perc = boss_health.get_percent();

        if perc < 0.4 && tentacle_data.speed_timer.is_finished() {
            tentacle_data.speed_timer.reset();
            // TODO: Single step
            let n: f32 = rand::thread_rng().gen_range(0.0..0.25);
            tentacle_data.current_speed = n;
        }

        if tentacle_data.shoot_timer.is_finished() {
            tentacle_data.shoot_timer.reset();

            shoot_enemy_bullet_fixed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BOSS1_TENTACLE_WEP,
                enemy_pos.translation,
                tentacle_data.current_angle,
                3,
                TAU,
            );

            // println!("Current pre-correction: {}", tentacle_data.current_angle);

            // println!("Current: {}", tentacle_data.current_angle);
        }
    }
}

#[derive(Component)]
pub struct SpawnTimer(Timer);

pub fn dasher_spawn_manager(
    mut commands: Commands,
    mut boss_q: Query<(&Health, &mut SpawnTimer, &Transform), (With<Boss1ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((hp, mut timer, transform)) = boss_q.single_mut() {
        timer.0.tick(time.delta());

        let perc = hp.get_percent();

        if perc < 0.2 && timer.0.is_finished() {
            timer.0.reset();
            // Transform is clone
            spawn_dasher1(&mut commands, &asset_server, *transform);
        }
    }
}
