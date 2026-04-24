// Skill check:
// (The room is split into 2 and the same randomness is used on both sides i.e. it's
// generally easier to dodge in the center, though you will be pushed to a side naturally)
// Part 1:
// Shots come downwards with random gaps between them.
//
// Part 2:
// Lightning strikes at counter mod 3 == 2 rows of tiles. Indicators appear at mod 3 == 1 rows of tiles.
// Repeats, incrementing counter
use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::{QUARTER_TILE_SIZE, TILE_SIZE},
    entities::{
        behaviour::{Triggerable, Triggered},
        collision::EntityCollide,
        enemies::HpHeight,
        enemy_shooting::shoot_enemy_bullet_fixed,
        health::Health,
        spawn::spawn_enemy,
    },
    stats::status::Invulnerable,
};
use bevy::prelude::*;
use rand::{self, Rng};

use super::BasicBossBundle;

#[derive(Component)]
pub struct Boss3ID;

// 33 tiles above boss2?
pub fn spawn_boss3(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/bosses/boss3.png"),
        Boss3Bundle::default(),
        Transform::from_xyz(TILE_SIZE * 80.0, TILE_SIZE * 206.5, 200.0),
    );
}

#[derive(Bundle)]
pub struct Boss3Bundle {
    basic: BasicBossBundle,
    collision: EntityCollide,
    id: Boss3ID,
    triggerable: Triggerable,
    invulnerable: Invulnerable,
    hp_drain_timer: HpTimer,
    downwards_manager: DownwardsManager,
    tile_damage: TileDamage,
}

#[derive(Component)]
pub struct DownwardsManager {
    timer: Timer,
}

#[derive(Component)]
pub struct TileDamage {
    first_free_tile: i8,
    timer: Timer,
}

#[derive(Component)]
pub struct HpTimer(Timer);

impl Default for Boss3Bundle {
    fn default() -> Self {
        Self {
            basic: BasicBossBundle::default().with_health(100.0), // Health doesn't matter - only the drain rate does
            collision: EntityCollide,
            id: Boss3ID,
            triggerable: Triggerable(TILE_SIZE * 9.0),
            invulnerable: Invulnerable(Timer::from_seconds(86400.0, TimerMode::Once)), // Should never end
            hp_drain_timer: HpTimer(Timer::from_seconds(1.0, TimerMode::Once)),
            downwards_manager: DownwardsManager {
                timer: Timer::from_seconds(0.75, TimerMode::Once),
            },
            tile_damage: TileDamage {
                first_free_tile: 2,
                timer: Timer::from_seconds(1.0, TimerMode::Once),
            },
        }
    }
}

impl HpHeight for Boss3Bundle {
    fn get_hp_y_offset() -> f32 {
        -88.4
    }
}

pub fn b3_hp_drainer(
    mut boss_q: Query<(&mut Health, &mut HpTimer), (With<Boss3ID>, With<Triggered>)>,
    time: Res<Time>,
) {
    if let Ok((mut hp, mut timer)) = boss_q.single_mut() {
        timer.0.tick(time.delta());

        let percent_drain: f32 = 0.025;

        let hp_max = hp.max;

        if timer.0.is_finished() {
            timer.0.reset();
            hp.current -= hp_max * percent_drain;
        };
    }
}

const BOSS3_WEP_DOWNWARDS: BulletStats = BulletStats {
    damage: 300.0,
    fire_rate: 0.3,
    lifetime: 2.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 9.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 60.0,
    height: 60.0,
};

// The room is 16 tiles wide
// Small loss + required loss
#[allow(clippy::cast_precision_loss)]
pub fn b3_downwards_shots(
    mut commands: Commands,
    mut boss_q: Query<(&mut DownwardsManager, &Transform), (With<Boss3ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((mut downwards_details, transform)) = boss_q.single_mut() {
        downwards_details.timer.tick(time.delta());

        if downwards_details.timer.is_finished() {
            downwards_details.timer.reset();

            let gap_size = 10;
            // Symmetrical on both halves of the room
            let gap = rand::thread_rng().gen_range(0..(32 - gap_size));
            for i in 0..64 {
                let temp = if i >= 32 { 32 + gap } else { gap };

                if i >= temp && i < temp + gap_size {
                    continue;
                }

                let x_pos = if i <= 32 {
                    // transform.translation.x - ((32 - i) as f32 * QUARTER_TILE_SIZE)
                    ((32 - i) as f32).mul_add(-QUARTER_TILE_SIZE, transform.translation.x)
                } else {
                    // transform.translation.x + ((i - 32) as f32 * QUARTER_TILE_SIZE)
                    ((i - 32) as f32).mul_add(QUARTER_TILE_SIZE, transform.translation.x)
                };

                let pos = Vec3 {
                    x: x_pos,
                    y: transform.translation.y,
                    z: 0.0,
                };

                shoot_enemy_bullet_fixed(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/square_bullet.png"),
                    BOSS3_WEP_DOWNWARDS,
                    pos,
                    -std::f32::consts::FRAC_PI_2,
                );
            }
        }
    }
}

// Going downwards decreases y
const BOSS3_TILES_START_Y: f32 = 206.5 * TILE_SIZE;
// X start is 72.5 * TILE_SIZE

const BOSS3_WARNING_TILE: BulletStats = BulletStats {
    damage: 0.0,
    fire_rate: 0.3,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: false,
    entity_piercing: true,
    width: 90.0,
    height: 90.0,
};

const BOSS3_LIGHTNING_STRIKE: BulletStats = BulletStats {
    damage: 500.0,
    fire_rate: 0.3,
    lifetime: 0.2,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: false,
    entity_piercing: false,
    width: 90.0,
    height: 90.0,
};

// The cast has to happen, the loss shouldn't be that great.
#[allow(clippy::cast_precision_loss)]
pub fn b3_ground_shots(
    mut commands: Commands,
    mut boss_q: Query<(&mut TileDamage, &Transform), (With<Boss3ID>, With<Triggered>)>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((mut tile, transform)) = boss_q.single_mut() {
        tile.timer.tick(time.delta());

        if tile.timer.is_finished() {
            tile.timer.reset();
            let mut counter = tile.first_free_tile;

            // let safe_mod = tile.first_free_tile % 3;
            let warning_mod = (tile.first_free_tile - 1) % 3;
            let shot_mod = (tile.first_free_tile - 2) % 3;

            while counter > 0 {
                if counter <= 16 {
                    if counter % 3 == warning_mod {
                        for i in 0..16 {
                            // let x_pos = starting_x_pos + i as f32;
                            let x_pos = if i < 8 {
                                // transform.translation.x - ((7.5 - i as f32) * TILE_SIZE)
                                (7.5 - i as f32).mul_add(-TILE_SIZE, transform.translation.x)
                            } else {
                                // transform.translation.x + ((i as f32 - 7.5) * TILE_SIZE)
                                (i as f32 - 7.5).mul_add(TILE_SIZE, transform.translation.x)
                            };

                            let pos = Vec3 {
                                x: x_pos,
                                // y: BOSS3_TILES_START_Y - (f32::from(counter) * TILE_SIZE),
                                y: f32::from(counter).mul_add(-TILE_SIZE, BOSS3_TILES_START_Y),
                                z: 0.0,
                            };

                            shoot_enemy_bullet_fixed(
                                &mut commands,
                                &asset_server,
                                String::from("sprites/bullets/warning_shot.png"),
                                BOSS3_WARNING_TILE,
                                pos,
                                0.0,
                            );
                        }
                    } else if counter % 3 == shot_mod {
                        // let row_y = BOSS3_TILES_START_Y + ((counter - 1) as f32 * TILE_SIZE);
                        for i in 0..16 {
                            let x_pos = if i < 8 {
                                // transform.translation.x - ((7.5 - i as f32) * TILE_SIZE)
                                (7.5 - i as f32).mul_add(-TILE_SIZE, transform.translation.x)
                            } else {
                                // transform.translation.x + ((i as f32 - 7.5) * TILE_SIZE)
                                (i as f32 - 7.5).mul_add(TILE_SIZE, transform.translation.x)
                            };

                            let pos = Vec3 {
                                x: x_pos,
                                // y: BOSS3_TILES_START_Y - (f32::from(counter) * TILE_SIZE),
                                y: f32::from(counter).mul_add(-TILE_SIZE, BOSS3_TILES_START_Y),
                                z: 0.0,
                            };

                            shoot_enemy_bullet_fixed(
                                &mut commands,
                                &asset_server,
                                String::from("sprites/bullets/damage_shot.png"),
                                BOSS3_LIGHTNING_STRIKE,
                                pos,
                                0.0,
                            );
                        }
                    }
                }
                counter -= 1;
            }

            tile.first_free_tile += 1;
        }
    }
}
