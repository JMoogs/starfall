use bevy::prelude::*;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        activity::EntityActive,
        behaviour::{self, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        enemy_shooting::{shoot_enemy_bullet_aimed, shoot_enemy_bullet_aimed_mult},
        spawn::spawn_enemy,
    },
    helpers::calc_dist_squared,
    player::movement::PlayerPos,
};

#[derive(Component)]
pub struct BanditID;

#[derive(Component)]
pub struct BanditShotTimer1(Timer);

#[derive(Bundle)]
pub struct BanditBundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    behaviour: behaviour::Chase,
    id: BanditID,
    shot_timer: BanditShotTimer1,
    triggerable: Triggerable,
}

impl Default for BanditBundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(200.0)
                .with_speed(450.0),
            collision: EntityCollide,
            behaviour: behaviour::Chase {
                max_chase_dist: TILE_SIZE * 16.0,
            },
            id: BanditID,
            shot_timer: BanditShotTimer1(Timer::from_seconds(
                1.0 / BANDIT_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 8.0),
        }
    }
}

impl HpHeight for BanditBundle {
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}

pub fn spawn_bandit(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/bandit.png"),
        BanditBundle::default(),
        transform,
    );
}

const BANDIT_WEP: BulletStats = BulletStats {
    damage: 20.0,
    // Shots per second
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: 1000.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub fn bandit_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    mut bandits_q: Query<
        (&Transform, &mut BanditShotTimer1),
        (With<BanditID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in bandits_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 8.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_aimed(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BANDIT_WEP,
                player_pos.0,
                transf.translation,
            );
        }
    }
}

const BUFF_BANDIT_WEP: BulletStats = BulletStats {
    damage: 60.0,
    // Shots per second
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: 1500.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

#[derive(Component)]
pub struct BuffBanditID;

#[derive(Component)]
pub struct BuffBanditShotTimer1(Timer);

#[derive(Bundle)]
pub struct BuffBanditBundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    behaviour: behaviour::Chase,
    id: BuffBanditID,
    shot_timer: BuffBanditShotTimer1,
    triggerable: Triggerable,
}

impl Default for BuffBanditBundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(800.0)
                .with_speed(500.0),
            collision: EntityCollide,
            behaviour: behaviour::Chase {
                max_chase_dist: TILE_SIZE * 30.0,
            },
            id: BuffBanditID,
            shot_timer: BuffBanditShotTimer1(Timer::from_seconds(
                1.0 / BANDIT_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 10.0),
        }
    }
}

impl HpHeight for BuffBanditBundle {
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}

pub fn spawn_buff_bandit(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/bandit2.png"),
        BuffBanditBundle::default(),
        transform,
    );
}

pub fn buff_bandit_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    mut bandits_q: Query<
        (&Transform, &mut BuffBanditShotTimer1),
        (With<BuffBanditID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer) in bandits_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 10.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_aimed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                BUFF_BANDIT_WEP,
                player_pos.0,
                transf.translation,
                3,
                std::f32::consts::FRAC_PI_6,
            );
        }
    }
}
