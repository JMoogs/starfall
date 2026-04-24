use bevy::prelude::*;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        activity::EntityActive,
        behaviour::{Chase, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        enemy_shooting::shoot_enemy_bullet_predictive_mult,
        spawn::spawn_enemy,
    },
    helpers::calc_dist_squared,
    player::movement::{LastPlayerPos, PlayerPos, PlayerSpeed},
};

#[derive(Component)]
pub struct Predictor1ID;

#[derive(Component)]
pub struct Predictor1ShotTimer1(Timer);

#[derive(Bundle)]
pub struct Predictor1Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Predictor1ID,
    shot_timer: Predictor1ShotTimer1,
    triggerable: Triggerable,
    chase: Chase,
}

impl Default for Predictor1Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(1350.0)
                .with_speed(TILE_SIZE),
            collision: EntityCollide,
            id: Predictor1ID,
            shot_timer: Predictor1ShotTimer1(Timer::from_seconds(
                1.0 / PREDICTOR1_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 20.0),
            chase: Chase {
                max_chase_dist: 7.0,
            },
        }
    }
}

const PREDICTOR1_WEP: BulletStats = BulletStats {
    damage: 150.0,
    fire_rate: 0.6,
    lifetime: 2.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 11.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

impl HpHeight for Predictor1Bundle {}

pub fn spawn_predictor1(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/predictor.png"),
        Predictor1Bundle::default(),
        transform,
    );
}

pub fn predictor1_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    last_pos: Res<LastPlayerPos>,
    player_speed: Res<PlayerSpeed>,
    mut aimers1_q: Query<
        (&Transform, &mut Predictor1ShotTimer1),
        (With<Predictor1ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in aimers1_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 20.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_predictive_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                PREDICTOR1_WEP,
                player_pos.0,
                transf.translation,
                last_pos.0,
                1.0,
                player_speed.0,
                3,
                std::f32::consts::FRAC_PI_6,
            );
        }
    }
}

#[derive(Component)]
pub struct Predictor2ID;

#[derive(Component)]
pub struct Predictor2ShotTimer1(Timer);

#[derive(Bundle)]
pub struct Predictor2Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Predictor2ID,
    shot_timer: Predictor2ShotTimer1,
    triggerable: Triggerable,
    chase: Chase,
}

impl Default for Predictor2Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(2200.0)
                .with_speed(TILE_SIZE),
            collision: EntityCollide,
            id: Predictor2ID,
            shot_timer: Predictor2ShotTimer1(Timer::from_seconds(
                1.0 / PREDICTOR2_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 20.0),
            chase: Chase {
                max_chase_dist: 7.0,
            },
        }
    }
}

const PREDICTOR2_WEP: BulletStats = BulletStats {
    damage: 200.0,
    fire_rate: 0.75,
    lifetime: 2.3,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 11.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

impl HpHeight for Predictor2Bundle {}

pub fn spawn_predictor2(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/predictor2.png"),
        Predictor2Bundle::default(),
        transform,
    );
}

pub fn predictor2_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    last_pos: Res<LastPlayerPos>,
    player_speed: Res<PlayerSpeed>,
    mut enemy_q: Query<
        (&Transform, &mut Predictor2ShotTimer1),
        (With<Predictor2ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in enemy_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 20.0).powi(2)
        {
            timer.0.reset();

            shoot_enemy_bullet_predictive_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                PREDICTOR2_WEP,
                player_pos.0,
                transf.translation,
                last_pos.0,
                1.0,
                player_speed.0,
                3,
                std::f32::consts::FRAC_PI_6,
            );
        }
    }
}
