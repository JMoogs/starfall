use bevy::prelude::*;

use crate::{
    bullet::{displacement_eq, BulletStats},
    constants::TILE_SIZE,
    entities::{
        activity::EntityActive,
        behaviour::{self, Triggerable, Triggered},
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        enemy_shooting::shoot_enemy_bullet_aimed_mult,
        spawn::spawn_enemy,
    },
    helpers::calc_dist_squared,
    player::movement::PlayerPos,
    stats::Speed,
};

#[derive(Component)]
pub struct CrusaderID;

#[derive(Component)]
pub struct CrusaderShotTimer1(Timer);

#[derive(Component)]
pub struct CrusaderShotCount(u8);

#[derive(Bundle)]
pub struct CrusaderBundle {
    basic: BasicEnemyBundle,
    collision: EntityCollide,
    behaviour: behaviour::Chase,
    id: CrusaderID,
    shot_timer: CrusaderShotTimer1,
    triggerable: Triggerable,
    shots: CrusaderShotCount,
}

impl Default for CrusaderBundle {
    fn default() -> Self {
        Self {
            basic: BasicEnemyBundle::default().with_health(6000.0),
            collision: EntityCollide,
            behaviour: behaviour::Chase {
                max_chase_dist: TILE_SIZE * 25.0,
            },
            id: CrusaderID,
            shot_timer: CrusaderShotTimer1(Timer::from_seconds(
                1.0 / CRUS_WEP.fire_rate,
                TimerMode::Once,
            )),
            triggerable: Triggerable(TILE_SIZE * 12.0),
            shots: CrusaderShotCount(1),
        }
    }
}

const CRUS_WEP: BulletStats = BulletStats {
    damage: 35.0,
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 11.5,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

impl HpHeight for CrusaderBundle {
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}

pub fn spawn_crusader(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    transform: Transform,
) {
    spawn_enemy(
        commands,
        asset_server,
        String::from("sprites/enemies/crusader.png"),
        CrusaderBundle::default(),
        transform,
    );
}

pub fn crusader_shoot(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    player_pos: Res<PlayerPos>,
    mut crusaders_q: Query<
        (
            &Transform,
            &mut CrusaderShotTimer1,
            &mut CrusaderShotCount,
            &mut Speed,
        ),
        (With<CrusaderID>, With<EntityActive>, With<Triggered>),
    >,
) {
    for (transf, mut timer, mut shots, mut speed) in crusaders_q.iter_mut() {
        timer.0.tick(time.delta());

        if timer.0.is_finished()
            && calc_dist_squared(player_pos.0, transf.translation) < (TILE_SIZE * 10.0).powi(2)
        {
            timer.0.reset();
            shoot_enemy_bullet_aimed_mult(
                &mut commands,
                &asset_server,
                String::from("sprites/bullets/default.png"),
                CRUS_WEP,
                player_pos.0,
                transf.translation,
                shots.0,
                std::f32::consts::FRAC_PI_4,
            );
            shots.0 += 1;
            speed.0 += 10.0;
        }
    }
}
