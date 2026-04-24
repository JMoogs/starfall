use bevy::prelude::*;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        activity::EntityActive,
        behaviour::{Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        enemy_shooting::shoot_enemy_bullet_aimed,
        spawn::spawn_enemy,
    },
    helpers::calc_dist_squared,
    player::movement::PlayerPos,
};

#[derive(Component)]
pub struct Aimer1ID;

#[derive(Component)]
pub struct Aimer1ShotTimer1(Timer);

#[derive(Bundle)]
pub struct Aimer1Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Aimer1ID,
    shot_timer: Aimer1ShotTimer1,
    triggerable: Triggerable,
}

impl Default for Aimer1Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default().with_health(1500.0),
            collision: EntityCollide,
            id: Aimer1ID,
            shot_timer: Aimer1ShotTimer1(Timer::from_seconds(
                1.0 / AIMER1_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 20.0),
        }
    }
}

impl HpHeight for Aimer1Bundle {}

// The default weapon for a level 1 aimer
const AIMER1_WEP: BulletStats = BulletStats {
    damage: 200.0,
    fire_rate: 0.3,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 20.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub fn spawn_aimer1(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/aimer.png"),
        Aimer1Bundle::default(),
        transform,
    );
}

pub fn aimer1_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    mut aimers1_q: Query<
        (&Transform, &mut Aimer1ShotTimer1),
        (With<Aimer1ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in aimers1_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 20.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_aimed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                AIMER1_WEP,
                player_pos.0,
                transf.translation,
            );
        }
    }
}

#[derive(Component)]
pub struct Aimer2ID;

#[derive(Component)]
pub struct Aimer2ShotTimer1(Timer);

#[derive(Bundle)]
pub struct Aimer2Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Aimer2ID,
    shot_timer: Aimer2ShotTimer1,
    triggerable: Triggerable,
}

impl Default for Aimer2Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default().with_health(2500.0),
            collision: EntityCollide,
            id: Aimer2ID,
            shot_timer: Aimer2ShotTimer1(Timer::from_seconds(
                1.0 / AIMER2_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 20.0),
        }
    }
}

impl HpHeight for Aimer2Bundle {}

const AIMER2_WEP: BulletStats = BulletStats {
    damage: 300.0,
    fire_rate: 0.4,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 25.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub fn spawn_aimer2(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/aimer2.png"),
        Aimer2Bundle::default(),
        transform,
    );
}

pub fn aimer2_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    mut aimers2_q: Query<
        (&Transform, &mut Aimer2ShotTimer1),
        (With<Aimer2ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in aimers2_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 20.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_aimed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                AIMER2_WEP,
                player_pos.0,
                transf.translation,
            );
        }
    }
}
