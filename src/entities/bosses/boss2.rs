// Boss 2:
// Phase 1: Shots at changing angle from top of the room
//     These shots change direction from shooting to the right, to the left, and back again, like a pendulum
//
// Phase 2: Downwards shots, with a single gap to walk through, changing direction on reaching end of the room.
//
// Phase 3: Chasing with slow 360 shotguns

use std::f32::consts::TAU;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::{FRAC_PI_15, HALF_TILE_SIZE, TILE_SIZE},
    entities::{
        behaviour::{AbsMovement, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::HpHeight,
        enemy_shooting::{shoot_enemy_bullet_fixed, shoot_enemy_bullet_fixed_mult},
        health::Health,
        spawn::spawn_enemy,
    },
    helpers::{calc_dist_squared, to_vec2, to_vec3},
    player::movement::PlayerPos,
};
use bevy::prelude::*;

use super::BasicBossBundle;

pub fn spawn_boss2(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/bosses/boss2.png"),
        Boss2Bundle::default(),
        Transform::from_xyz(TILE_SIZE * 80.0, TILE_SIZE * 173.5, 200.0),
    );
}

#[derive(Component)]
pub struct Boss2ID;

#[derive(Bundle)]
pub struct Boss2Bundle {
    basic: BasicBossBundle,
    collision: EntityCollide,
    id: Boss2ID,
    triggerable: Triggerable,
    phase_1_details: Phase1Details,
    phase_2_details: Phase2Details,
    phase_3_details: Phase3Details,
}

#[derive(Component)]
pub struct Phase1Details {
    anticheat_shot_timer: Timer,
    moving_shot_timer: Timer,
    current_angle: f32,
    angle_dir: bool,
    shotgun_timer: Timer,
}

#[derive(Component)]
pub struct Phase2Details {
    shot_timer: Timer,
    gap_tile_start: i8,
    gap_dir: bool,
}

#[derive(Component)]
pub struct Phase3Details {
    dash_timer: Timer,
}

impl Default for Boss2Bundle {
    fn default() -> Self {
        Self {
            // 20k is default hp
            // 3 tiles is default speed
            basic: BasicBossBundle::default()
                .with_health(60_000.0)
                .with_speed(TILE_SIZE * 8.0),
            collision: EntityCollide,
            id: Boss2ID,
            triggerable: Triggerable(TILE_SIZE * 14.0),
            phase_1_details: Phase1Details {
                anticheat_shot_timer: Timer::from_seconds(0.1, TimerMode::Once),
                moving_shot_timer: Timer::from_seconds(0.15, TimerMode::Once),
                current_angle: std::f32::consts::PI,
                angle_dir: true,
                shotgun_timer: Timer::from_seconds(5.0, TimerMode::Once),
            },
            phase_2_details: Phase2Details {
                shot_timer: Timer::from_seconds(0.2, TimerMode::Once),
                gap_tile_start: 0,
                gap_dir: true,
            },
            phase_3_details: Phase3Details {
                dash_timer: Timer::from_seconds(1.5, TimerMode::Once),
            },
        }
    }
}

impl HpHeight for Boss2Bundle {
    fn get_hp_y_offset() -> f32 {
        -88.4
    }
}

const BOSS1_WEP_PHASE_1_DEFAULT: BulletStats = BulletStats {
    damage: 300.0,
    fire_rate: 0.3,
    lifetime: 1.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 9.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 50.0,
    height: 50.0,
};

const BOSS1_WEP_PHASE_1_SHOTGUN: BulletStats = BOSS1_WEP_PHASE_1_DEFAULT
    .with_damage(100.0)
    .with_displacement_mult(TILE_SIZE * 3.0)
    .with_lifetime(6.0);

const BOSS1_WEP_PHASE_1_ANTICHEAT: BulletStats = BOSS1_WEP_PHASE_1_DEFAULT.with_damage(50.0);

pub fn b2_phase_1_manager(
    mut commands: Commands,
    mut boss_q: Query<(&Health, &mut Phase1Details, &Transform), (With<Boss2ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((hp, mut phase_details, transform)) = boss_q.single_mut() {
        if hp.get_percent() < 0.7 {
            return;
        }
        phase_details.anticheat_shot_timer.tick(time.delta());
        phase_details.moving_shot_timer.tick(time.delta());
        phase_details.shotgun_timer.tick(time.delta());

        if phase_details.anticheat_shot_timer.is_finished() {
            phase_details.anticheat_shot_timer.reset();
            shoot_enemy_bullet_fixed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS1_WEP_PHASE_1_ANTICHEAT,
                transform.translation,
                0.0,
            );
            shoot_enemy_bullet_fixed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS1_WEP_PHASE_1_ANTICHEAT,
                transform.translation,
                std::f32::consts::PI,
            );
        }

        if phase_details.shotgun_timer.is_finished() {
            phase_details.shotgun_timer.reset();
            shoot_enemy_bullet_fixed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS1_WEP_PHASE_1_SHOTGUN,
                transform.translation,
                -std::f32::consts::FRAC_PI_2,
                20,
                std::f32::consts::PI,
            );
        }

        if phase_details.moving_shot_timer.is_finished() {
            phase_details.moving_shot_timer.reset();
            shoot_enemy_bullet_fixed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS1_WEP_PHASE_1_DEFAULT,
                transform.translation,
                phase_details.current_angle + std::f32::consts::PI,
            );
            // The angle must stay between 0 and PI (another PI is added to adjust)
            phase_details.current_angle = if phase_details.angle_dir {
                phase_details.current_angle + FRAC_PI_15
            } else {
                phase_details.current_angle - FRAC_PI_15
            };

            if phase_details.current_angle > std::f32::consts::PI {
                phase_details.angle_dir = !phase_details.angle_dir;
                phase_details.current_angle = std::f32::consts::PI;
            } else if phase_details.current_angle < 0.0 {
                phase_details.angle_dir = !phase_details.angle_dir;
                phase_details.current_angle = 0.0;
            }
        }
    }
}

const BOSS1_WEP_PHASE_2: BulletStats = BulletStats {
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

pub fn b2_phase_2_manager(
    mut commands: Commands,
    mut boss_q: Query<(&Health, &mut Phase2Details, &Transform), (With<Boss2ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((hp, mut phase_details, transform)) = boss_q.single_mut() {
        if hp.get_percent() > 0.7 || hp.get_percent() < 0.3 {
            return;
        }
        phase_details.shot_timer.tick(time.delta());

        if phase_details.shot_timer.is_finished() {
            phase_details.shot_timer.reset();

            // 16 tile wide

            let gap_size = 4;
            for i in 0..32 {
                if i >= phase_details.gap_tile_start && i < phase_details.gap_tile_start + gap_size
                {
                    continue;
                }
                let x_pos = if i <= 16 {
                    // transform.translation.x - (f32::from(16 - i) * HALF_TILE_SIZE)
                    f32::from(16 - i).mul_add(-HALF_TILE_SIZE, transform.translation.x)
                } else {
                    // transform.translation.x + (f32::from(i - 16) * HALF_TILE_SIZE)
                    f32::from(i - 16).mul_add(HALF_TILE_SIZE, transform.translation.x)
                };

                let pos = Vec3 {
                    x: x_pos,
                    y: transform.translation.y,
                    z: 0.0, // gets overwritten anyways
                };

                shoot_enemy_bullet_fixed(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/default.png"),
                    BOSS1_WEP_PHASE_2,
                    pos,
                    -std::f32::consts::FRAC_PI_2,
                );
            }
            if phase_details.gap_dir {
                phase_details.gap_tile_start += 1;
            } else {
                // Using i8 to prevent underflow here
                phase_details.gap_tile_start -= 1;
            }

            // Needs to adjust as gap is always calculated to the right
            if phase_details.gap_tile_start >= (32 - gap_size) || phase_details.gap_tile_start < 0 {
                phase_details.gap_dir = !phase_details.gap_dir;
            }
        }
    }
}

const BOSS1_WEP_PHASE_3: BulletStats = BulletStats {
    damage: 200.0,
    fire_rate: 0.3,
    lifetime: 6.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 2.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 50.0,
    height: 50.0,
};

pub fn b2_phase_3_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &Health,
            &mut Phase3Details,
            &Transform,
            Option<&AbsMovement>,
        ),
        (With<Boss2ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
) {
    if let Ok((entity, hp, mut phase_details, transform, moving)) = boss_q.single_mut() {
        if hp.get_percent() > 0.3 {
            return;
        }
        phase_details.dash_timer.tick(time.delta());

        if let Some(pos) = moving {
            if calc_dist_squared(transform.translation, to_vec3(pos.0)) < 25.0 {
                commands.entity(entity).remove::<AbsMovement>();
                shoot_enemy_bullet_fixed_mult(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/circle_bullet.png"),
                    BOSS1_WEP_PHASE_3,
                    transform.translation,
                    0.0,
                    25,
                    TAU,
                );
                phase_details.dash_timer.reset();
            }
            return;
        }

        if phase_details.dash_timer.is_finished()
            && calc_dist_squared(player_pos.0, transform.translation) < (TILE_SIZE * 8.0).powi(2)
        {
            commands
                .entity(entity)
                .insert(AbsMovement(to_vec2(player_pos.0)));
        }
    }
}
