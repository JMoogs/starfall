use std::f32::consts::{FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, TAU};

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        behaviour::{AbsMovement, Chase, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{
            aimers::spawn_aimer2, crusader::spawn_crusader, dashers::spawn_dasher2,
            predictors::spawn_predictor2, HpHeight,
        },
        enemy_shooting::{
            shoot_enemy_bullet_aimed, shoot_enemy_bullet_aimed_mult, shoot_enemy_bullet_fixed,
            shoot_enemy_bullet_fixed_mult, shoot_enemy_bullet_predictive_mult,
        },
        health::Health,
        spawn::spawn_enemy,
    },
    helpers::{calc_dist_squared, to_vec3},
    player::{
        movement::{PlayerPos, PlayerSpeed},
        Player,
    },
    stats::{
        status::{Invulnerable, Silenced},
        Speed,
    },
};
use bevy::prelude::*;
use rand::{self, seq::SliceRandom, Rng};

use super::BasicBossBundle;

#[derive(Component)]
pub struct Boss4ID;

const B4_TOP_LEFT: Vec2 = Vec2::new(68.0 * TILE_SIZE, 245.0 * TILE_SIZE);
const B4_TOP_RIGHT: Vec2 = Vec2::new(92.0 * TILE_SIZE, 245.0 * TILE_SIZE);
const B4_BOTTOM_LEFT: Vec2 = Vec2::new(68.0 * TILE_SIZE, 225.0 * TILE_SIZE);
const B4_BOTTOM_RIGHT: Vec2 = Vec2::new(92.0 * TILE_SIZE, 225.0 * TILE_SIZE);

const B4_MIDDLE_LEFT: Vec2 = Vec2::new(68.0 * TILE_SIZE, 235.0 * TILE_SIZE);
const B4_MIDDLE_RIGHT: Vec2 = Vec2::new(92.0 * TILE_SIZE, 235.0 * TILE_SIZE);
const B4_TOP_MIDDLE: Vec2 = Vec2::new(80.0 * TILE_SIZE, 245.0 * TILE_SIZE);
const B4_BOTTOM_MIDDLE: Vec2 = Vec2::new(80.0 * TILE_SIZE, 225.0 * TILE_SIZE);

const B4_MIDDLE_MIDDLE: Vec2 = Vec2::new(80.0 * TILE_SIZE, 235.0 * TILE_SIZE);

const MOVEMENT_POINTS: [Vec2; 9] = [
    B4_TOP_LEFT,
    B4_TOP_RIGHT,
    B4_BOTTOM_LEFT,
    B4_BOTTOM_RIGHT,
    B4_MIDDLE_LEFT,
    B4_MIDDLE_RIGHT,
    B4_TOP_MIDDLE,
    B4_BOTTOM_MIDDLE,
    B4_MIDDLE_MIDDLE,
];

pub fn spawn_boss4(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/bosses/boss4.png"),
        Boss4Bundle::default(),
        Transform::from_xyz(B4_MIDDLE_MIDDLE.x, B4_MIDDLE_MIDDLE.y, 200.0),
    );
}

impl Default for Boss4Bundle {
    fn default() -> Self {
        Self {
            basic: BasicBossBundle::default()
                .with_health(70_000.0)
                .with_speed(TILE_SIZE * 8.0),
            collision: EntityCollide,
            id: Boss4ID,
            triggerable: Triggerable(TILE_SIZE * 13.0),
            phase_1: B4Phase1::default(),
            phase_2: B4Phase2::default(),
            phase_3: B4Phase3::default(),
            phase_4: B4Phase4::default(),
            phase_5: B4Phase5::default(),
        }
    }
}

impl HpHeight for Boss4Bundle {
    fn get_hp_y_offset() -> f32 {
        -88.4
    }
}

#[derive(Bundle)]
pub struct Boss4Bundle {
    basic: BasicBossBundle,
    collision: EntityCollide,
    id: Boss4ID,
    triggerable: Triggerable,
    phase_1: B4Phase1,
    phase_2: B4Phase2,
    phase_3: B4Phase3,
    phase_4: B4Phase4,
    phase_5: B4Phase5,
}

#[derive(Component)]
pub struct B4Phase1 {
    aimed_timer: Timer,
    shotgun_timer: Timer,
    movement_timer: Timer,
}

impl Default for B4Phase1 {
    fn default() -> Self {
        Self {
            aimed_timer: Timer::from_seconds(1.0, TimerMode::Once),
            shotgun_timer: Timer::from_seconds(3.0, TimerMode::Once),
            movement_timer: Timer::from_seconds(6.0, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct B4Phase2 {
    shot_timer: Timer,
}

impl Default for B4Phase2 {
    fn default() -> Self {
        Self {
            shot_timer: Timer::from_seconds(0.1, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct B4Phase3 {
    shot_timer: Timer,
}

impl Default for B4Phase3 {
    fn default() -> Self {
        Self {
            shot_timer: Timer::from_seconds(1.0, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct B4Phase4 {
    crus_spawn_timer: Timer,
    dasher_spawn_timer: Timer,
    predictor_spawn_timer: Timer,
    aimer_spawn_timer: Timer,
    hp_drain_timer: Timer,
}

impl Default for B4Phase4 {
    fn default() -> Self {
        Self {
            crus_spawn_timer: Timer::from_seconds(10.0, TimerMode::Once),
            dasher_spawn_timer: Timer::from_seconds(7.5, TimerMode::Once),
            predictor_spawn_timer: Timer::from_seconds(7.5, TimerMode::Once),
            aimer_spawn_timer: Timer::from_seconds(5.5, TimerMode::Once),
            hp_drain_timer: Timer::from_seconds(1.0, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct B4Phase5 {
    shot_timer: Timer,
    direction: bool,
    current_angle: f32,
    shotgun_timer: Timer,
    aimed_timer: Timer,
}

impl Default for B4Phase5 {
    fn default() -> Self {
        Self {
            shot_timer: Timer::from_seconds(0.1, TimerMode::Once),
            direction: true,
            current_angle: 0.0,
            shotgun_timer: Timer::from_seconds(1.8, TimerMode::Once),
            aimed_timer: Timer::from_seconds(5.0, TimerMode::Once),
        }
    }
}

impl B4Phase5 {
    fn correct_angle(&mut self) {
        if self.current_angle > TAU {
            self.current_angle %= TAU;
        }
        if self.current_angle < -TAU {
            self.current_angle = -(self.current_angle.abs() % TAU);
        }
    }
}

const BOSS4_WEP_SHOTGUN: BulletStats = BulletStats {
    damage: 100.0,
    fire_rate: 0.3,
    lifetime: 7.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 5.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 50.0,
    height: 50.0,
};

const BOSS4_WEP_AIMED: BulletStats = BulletStats {
    damage: 400.0,
    fire_rate: 0.3,
    lifetime: 2.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 10.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

const BOSS4_WEP_PREDICTIVE: BulletStats = BulletStats {
    damage: 325.0,
    fire_rate: 0.3,
    lifetime: 1.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

const BOSS4_WEP_RANDOM: BulletStats = BulletStats {
    damage: 350.0,
    fire_rate: 0.3,
    lifetime: 2.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 13.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

const BOSS4_WEP_TENTACLE: BulletStats = BulletStats {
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

pub fn b4_phase_1_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &Health,
            &mut B4Phase1,
            &Transform,
            Option<&AbsMovement>,
        ),
        (With<Boss4ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
) {
    if let Ok((entity, hp, mut phase_details, transform, moving)) = boss_q.single_mut() {
        if hp.get_percent() < 0.8 {
            return;
        }

        phase_details.shotgun_timer.tick(time.delta());
        phase_details.aimed_timer.tick(time.delta());
        phase_details.movement_timer.tick(time.delta());

        if phase_details.shotgun_timer.is_finished() {
            phase_details.shotgun_timer.reset();
            shoot_enemy_bullet_fixed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS4_WEP_SHOTGUN,
                transform.translation,
                0.0,
                30,
                TAU,
            );
        }

        if phase_details.aimed_timer.is_finished() {
            phase_details.aimed_timer.reset();
            shoot_enemy_bullet_aimed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BOSS4_WEP_AIMED,
                player_pos.0,
                transform.translation,
                5,
                FRAC_PI_4,
            );
        }

        if let Some(pos) = moving {
            if calc_dist_squared(transform.translation, to_vec3(pos.0)) < 25.0 {
                commands.entity(entity).remove::<AbsMovement>();
            }
        } else if phase_details.movement_timer.is_finished() {
            phase_details.movement_timer.reset();
            commands.entity(entity).insert(AbsMovement(
                *MOVEMENT_POINTS.choose(&mut rand::thread_rng()).unwrap(),
            ));
        }
    }
}

pub fn b4_phase_2_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &Health,
            &mut B4Phase2,
            &Transform,
            Option<&AbsMovement>,
        ),
        (With<Boss4ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((entity, hp, mut phase_details, transform, moving)) = boss_q.single_mut() {
        if hp.get_percent() > 0.8 || hp.get_percent() < 0.6 {
            if moving.is_some() && hp.get_percent() > 0.5 && hp.get_percent() < 0.6 {
                commands.entity(entity).remove::<AbsMovement>();
            }
            return;
        }

        let mut rng = rand::thread_rng();

        phase_details.shot_timer.tick(time.delta());

        if phase_details.shot_timer.is_finished() {
            phase_details.shot_timer.reset();
            let dir = rng.gen_range(0.0..TAU);
            shoot_enemy_bullet_fixed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BOSS4_WEP_RANDOM,
                transform.translation,
                dir,
            );
        }

        if let Some(move_amount) = moving {
            if calc_dist_squared(transform.translation, to_vec3(move_amount.0)) < 25.0 {
                commands.entity(entity).remove::<AbsMovement>();
            }
        } else {
            let x_move = rng.gen_range(68.0..92.0) * TILE_SIZE;
            let y_move = rng.gen_range(225.0..245.0) * TILE_SIZE;
            commands
                .entity(entity)
                .insert(AbsMovement(Vec2::new(x_move, y_move)));
        }
    }
}

pub fn b4_phase_3_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &Health,
            &mut B4Phase3,
            &Transform,
            &mut Speed,
            Option<&Chase>,
        ),
        (With<Boss4ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_q: Query<(Entity, Option<&Silenced>), With<Player>>,
    player_speed: Res<PlayerSpeed>,
    player_pos: Res<PlayerPos>,
    last_player_pos: Res<PlayerPos>,
) {
    if let Ok((entity, hp, mut phase_details, transform, mut speed, chasing)) =
        boss_q.single_mut()
    {
        if hp.get_percent() > 0.6 {
            return;
        }
        if hp.get_percent() < 0.4 && chasing.is_none() {
            return;
        } else if hp.get_percent() < 0.4 && chasing.is_some() {
            commands.entity(entity).remove::<Chase>();
            return;
        }

        if let Ok((p_entity, silenced_check)) = player_q.single() {
            if hp.get_percent() < 0.5 && silenced_check.is_none() {
                commands
                    .entity(p_entity)
                    .insert(Silenced(Timer::from_seconds(1000.0, TimerMode::Once)));
            }
        }

        phase_details.shot_timer.tick(time.delta());

        if chasing.is_none() {
            // So the player won't 100% die no matter their speed
            // Also makes speedy stronger as it's not affected.
            speed.0 = player_speed.0 - 50.0;
            commands.entity(entity).insert(Chase {
                max_chase_dist: TILE_SIZE * 100.0, // Should always be chasing
            });
        }

        if phase_details.shot_timer.is_finished() {
            phase_details.shot_timer.reset();
            shoot_enemy_bullet_predictive_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BOSS4_WEP_PREDICTIVE,
                player_pos.0,
                transform.translation,
                last_player_pos.0,
                1.0,
                player_speed.0,
                5,
                FRAC_PI_3,
            );
        }
    }
}

pub fn b4_phase_4_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &mut Health,
            &mut B4Phase4,
            Option<&AbsMovement>,
            Option<&Invulnerable>,
        ),
        (With<Boss4ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
) {
    if let Ok((entity, mut hp, mut phase_details, moving, invuln)) = boss_q.single_mut() {
        if hp.get_percent() > 0.4 || hp.get_percent() < 0.2 {
            return;
        }
        // At what point do I make a loop
        phase_details.hp_drain_timer.tick(time.delta());
        phase_details.crus_spawn_timer.tick(time.delta());
        phase_details.aimer_spawn_timer.tick(time.delta());
        phase_details.dasher_spawn_timer.tick(time.delta());
        phase_details.predictor_spawn_timer.tick(time.delta());

        let mut rng = rand::thread_rng();

        if phase_details.crus_spawn_timer.is_finished() {
            phase_details.crus_spawn_timer.reset();
            let x_spawn = rng.gen_range(68.0..92.0) * TILE_SIZE;
            let y_spawn = rng.gen_range(225.0..245.0) * TILE_SIZE;
            let transform = Transform::from_xyz(x_spawn, y_spawn, 100.0); // Pretty sure Z gets overwritten
            spawn_crusader(&mut commands, &asset_server, transform);
        }

        if phase_details.aimer_spawn_timer.is_finished() {
            phase_details.aimer_spawn_timer.reset();
            let x_spawn = rng.gen_range(68.0..92.0) * TILE_SIZE;
            let y_spawn = rng.gen_range(225.0..245.0) * TILE_SIZE;
            let transform = Transform::from_xyz(x_spawn, y_spawn, 100.0);
            spawn_aimer2(&mut commands, &asset_server, transform);
        }

        if phase_details.dasher_spawn_timer.is_finished() {
            phase_details.dasher_spawn_timer.reset();
            let x_spawn = rng.gen_range(68.0..92.0) * TILE_SIZE;
            let y_spawn = rng.gen_range(225.0..245.0) * TILE_SIZE;
            let transform = Transform::from_xyz(x_spawn, y_spawn, 100.0);
            spawn_dasher2(&mut commands, &asset_server, transform);
        }

        if phase_details.predictor_spawn_timer.is_finished() {
            phase_details.predictor_spawn_timer.reset();
            let x_spawn = rng.gen_range(68.0..92.0) * TILE_SIZE;
            let y_spawn = rng.gen_range(225.0..245.0) * TILE_SIZE;
            let transform = Transform::from_xyz(x_spawn, y_spawn, 100.0);
            spawn_predictor2(&mut commands, &asset_server, transform);
        }

        if moving.is_none() {
            commands
                .entity(entity)
                .insert(AbsMovement(B4_MIDDLE_MIDDLE));
        }

        if invuln.is_none() {
            commands
                .entity(entity)
                .insert(Invulnerable(Timer::from_seconds(40.0, TimerMode::Once)));
        }

        if phase_details.hp_drain_timer.is_finished() {
            let percent_drain: f32 = 0.025;
            let hp_max_phase = hp.max / 5.0;
            phase_details.hp_drain_timer.reset();
            hp.current -= hp_max_phase * percent_drain;
        }
    }
}

pub fn b4_phase_5_manager(
    mut commands: Commands,
    mut boss_q: Query<
        (
            Entity,
            &Health,
            &mut B4Phase5,
            &Transform,
            Option<&AbsMovement>,
            Option<&Invulnerable>,
        ),
        (With<Boss4ID>, With<Triggered>),
    >,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
) {
    if let Ok((entity, hp, mut phase_details, transform, moving, invulnerable)) =
        boss_q.single_mut()
    {
        if hp.get_percent() > 0.2 {
            return;
        }

        if invulnerable.is_some() {
            commands.entity(entity).remove::<Invulnerable>();
        }

        if moving.is_some() {
            commands.entity(entity).remove::<AbsMovement>();
        }

        phase_details.shot_timer.tick(time.delta());
        phase_details.shotgun_timer.tick(time.delta());
        phase_details.aimed_timer.tick(time.delta());

        let rand_num: u16 = rand::thread_rng().gen_range(0..1000);
        if rand_num == 0 {
            phase_details.direction = !phase_details.direction;
        }

        // mul_add optimized
        phase_details.current_angle = if phase_details.direction {
            time.delta_secs()
                .mul_add(FRAC_PI_6, phase_details.current_angle)
            // phase_details.current_angle + (time.delta_secs() * FRAC_PI_6)
        } else {
            time.delta_secs()
                .mul_add(-FRAC_PI_6, phase_details.current_angle)
            // phase_details.current_angle - (time.delta_secs() * FRAC_PI_6)
        };

        phase_details.correct_angle();

        if phase_details.shot_timer.is_finished() {
            phase_details.shot_timer.reset();

            shoot_enemy_bullet_fixed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/rebound.png"),
                BOSS4_WEP_TENTACLE,
                transform.translation,
                phase_details.current_angle,
                5,
                TAU,
            );
        }

        if phase_details.shotgun_timer.is_finished() {
            phase_details.shotgun_timer.reset();

            shoot_enemy_bullet_fixed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/circle_bullet.png"),
                BOSS4_WEP_SHOTGUN,
                transform.translation,
                0.0,
                25,
                TAU,
            );
        }

        if phase_details.aimed_timer.is_finished() {
            phase_details.aimed_timer.reset();

            shoot_enemy_bullet_aimed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BOSS4_WEP_AIMED
                    .with_damage(500.0)
                    .with_lifetime(10.0)
                    .with_displacement_mult(TILE_SIZE * 4.0),
                player_pos.0,
                transform.translation,
            );
        }
    }
}
