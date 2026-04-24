use bevy::prelude::*;

use crate::{
    entities::{
        collision::EntityCollide,
        enemies::{BasicEnemyBundle, HpHeight},
        spawn::spawn_enemy,
    },
    map::{Switch1, Switch2},
};

#[derive(Bundle)]
pub struct Switch1Bundle {
    id: Switch1,
    basic: BasicEnemyBundle,
    collision: EntityCollide,
}

impl Default for Switch1Bundle {
    fn default() -> Self {
        Self {
            id: Switch1,
            basic: BasicEnemyBundle::default().with_health(3000.0),
            collision: EntityCollide,
        }
    }
}

impl HpHeight for Switch1Bundle {
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}

#[derive(Bundle)]
pub struct Switch2Bundle {
    id: Switch2,
    basic: BasicEnemyBundle,
    collision: EntityCollide,
}

impl Default for Switch2Bundle {
    fn default() -> Self {
        Self {
            id: Switch2,
            basic: BasicEnemyBundle::default().with_health(5000.0),
            collision: EntityCollide,
        }
    }
}

impl HpHeight for Switch2Bundle {
    fn get_hp_y_offset() -> f32 {
        -50.0
    }
}

pub fn spawn_switch1(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/enemies/switch.png"),
        Switch1Bundle::default(),
        Transform::from_xyz(7200.0, 6920.0, 90.0),
    );
}

pub fn spawn_switch2_1(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/enemies/switch.png"),
        Switch2Bundle::default(),
        Transform::from_xyz(1800.0, 10440.0, 90.0),
    );
}

pub fn spawn_switch2_2(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_enemy(
        &mut commands,
        &asset_server,
        String::from("sprites/enemies/switch.png"),
        Switch2Bundle::default(),
        Transform::from_xyz(12600.0, 10440.0, 90.0),
    );
}
