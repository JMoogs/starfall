use bevy::prelude::*;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        activity::EntityActive,
        behaviour::{AbsMovement, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        enemy_shooting::shoot_enemy_bullet_fixed,
        spawn::spawn_enemy,
    },
    helpers::{calc_dist_squared, to_vec2, to_vec3},
    player::movement::PlayerPos,
};

#[derive(Component)]
pub struct Dasher1ID;

#[derive(Component)]
pub struct Dasher1Timer1(Timer);

#[derive(Bundle)]
pub struct Dasher1Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Dasher1ID,
    timer: Dasher1Timer1,
    triggerable: Triggerable,
}

impl Default for Dasher1Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(1200.0)
                .with_speed(900.0),
            collision: EntityCollide,
            id: Dasher1ID,
            timer: Dasher1Timer1(Timer::from_seconds(2.0, TimerMode::Once)),
            triggerable: Triggerable(TILE_SIZE * 10.0),
        }
    }
}

const DASHER1_WEP: BulletStats = BulletStats {
    damage: 250.0,
    angle: 0.0,
    base_pos: Vec3::ZERO,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 60.0,
    height: 60.0,
    lifetime: 4.0,
    fire_rate: 1.0,
};

impl HpHeight for Dasher1Bundle {}

pub fn spawn_dasher1(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/dasher.png"),
        Dasher1Bundle::default(),
        transform,
    );
}

pub fn dasher1_manager(
    mut commands: Commands,
    time: Res<Time>,
    player_pos: Res<PlayerPos>,
    asset_server: Res<AssetServer>,
    mut dashers_q: Query<
        (Entity, &Transform, &mut Dasher1Timer1, Option<&AbsMovement>),
        (With<Dasher1ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (entity, transf, mut timer, moving) in dashers_q.iter_mut() {
        timer.0.tick(time.delta());

        if let Some(pos) = moving {
            // If the dash is finished, shoot and reset the timer
            if calc_dist_squared(transf.translation, to_vec3(pos.0)) < 25.0 {
                commands.entity(entity).remove::<AbsMovement>();
                shoot_enemy_bullet_fixed(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/square_bullet.png"),
                    DASHER1_WEP,
                    transf.translation,
                    0.0,
                );
                timer.0.reset();
            }
            // Else continue moving
            return;
        }

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 8.0).powi(2)
        {
            commands
                .entity(entity)
                .insert(AbsMovement(to_vec2(player_pos.0)));
            return;
        }
    }
}

#[derive(Component)]
pub struct Dasher2ID;

#[derive(Component)]
pub struct Dasher2Timer1(Timer);

#[allow(dead_code)]
#[derive(Component)]
pub struct CompletedDash2;

#[derive(Bundle)]
pub struct Dasher2Bundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    id: Dasher2ID,
    timer: Dasher2Timer1,
    triggerable: Triggerable,
}

impl Default for Dasher2Bundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default()
                .with_health(2000.0)
                .with_speed(1200.0),
            collision: EntityCollide,
            id: Dasher2ID,
            timer: Dasher2Timer1(Timer::from_seconds(1.8, TimerMode::Once)),
            triggerable: Triggerable(TILE_SIZE * 10.0),
        }
    }
}

const DASHER2_WEP: BulletStats = BulletStats {
    damage: 325.0,
    angle: 0.0,
    base_pos: Vec3::ZERO,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 60.0,
    height: 60.0,
    lifetime: 4.3,
    fire_rate: 1.0,
};

impl HpHeight for Dasher2Bundle {}

pub fn spawn_dasher2(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/dasher2.png"),
        Dasher2Bundle::default(),
        transform,
    );
}

pub fn dasher2_manager(
    mut commands: Commands,
    time: Res<Time>,
    player_pos: Res<PlayerPos>,
    asset_server: Res<AssetServer>,
    mut dashers_q: Query<
        (Entity, &Transform, &mut Dasher2Timer1, Option<&AbsMovement>),
        (With<Dasher2ID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (entity, transf, mut timer, moving) in dashers_q.iter_mut() {
        timer.0.tick(time.delta());

        if let Some(pos) = moving {
            // If the dash is finished, shoot and reset the timer
            if calc_dist_squared(transf.translation, to_vec3(pos.0)) < 25.0 {
                commands.entity(entity).remove::<AbsMovement>();
                shoot_enemy_bullet_fixed(
                    &mut commands,
                    &asset_server,
                    String::from("sprites/bullets/square_bullet.png"),
                    DASHER2_WEP,
                    transf.translation,
                    0.0,
                );
                timer.0.reset();
            }
            // Else continue moving
            return;
        }

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 8.0).powi(2)
        {
            commands
                .entity(entity)
                .insert(AbsMovement(to_vec2(player_pos.0)));
            return;
        }
    }
}
