// Three types of shots:
// 1) Fixed - Aimed at an angle around the boss.
// 2) Aimed - Aimed at the player's current location (Fixed angle = angle to player position)
// 3) Predictive - Aimed at where the player is predicted to be in X seconds (Aimed angle = angle to player's projected position)

#![allow(dead_code)]
use bevy::prelude::*;

use crate::bullet::BulletStats;

#[derive(Component)]
pub struct EnemyBullet;

pub fn shoot_enemy_bullet_fixed(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    enemy_pos: Vec3,
    direction: f32,
) {
    let bullet_pos_x = (bullet.width / 2.0).mul_add(direction.cos(), enemy_pos.x);
    let bullet_pos_y = (bullet.width / 2.0).mul_add(direction.sin(), enemy_pos.y);

    commands.spawn((
        Sprite::from_image(asset_server.load(sprite)),
        Transform::from_xyz(bullet_pos_x, bullet_pos_y, 90.0)
            .with_scale(Vec3::splat(0.4))
            .with_rotation(Quat::from_rotation_z(direction)),
        EnemyBullet,
        bullet.with_base_pos(enemy_pos).with_angle(direction),
    ));
}

pub fn shoot_enemy_bullet_aimed(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    player_pos: Vec3,
    enemy_pos: Vec3,
) {
    let dir = player_pos - enemy_pos;
    let dir = (dir.y).atan2(dir.x);

    shoot_enemy_bullet_fixed(commands, asset_server, sprite, bullet, enemy_pos, dir);
}

pub fn shoot_enemy_bullet_predictive(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    player_pos: Vec3,
    enemy_pos: Vec3,
    last_player_pos: Vec3,
    seconds_prediction: f32,
    player_speed: f32,
) {
    // Find where the player is projected to be based on their current trajectory and speed.
    let move_dir = player_pos - last_player_pos;
    let proj_pos = player_pos + (move_dir.normalize_or_zero() * seconds_prediction * player_speed);

    shoot_enemy_bullet_aimed(commands, asset_server, sprite, bullet, proj_pos, enemy_pos);
}

pub fn shoot_enemy_bullet_fixed_mult(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    enemy_pos: Vec3,
    direction: f32,
    shot_count: u8,
    max_angle: f32,
) {
    if shot_count == 0 {
        panic!("Cannot shoot with a shot count of 0")
    } else if shot_count == 1 {
        shoot_enemy_bullet_fixed(commands, asset_server, sprite, bullet, enemy_pos, direction);
        return;
    }

    let spacing = max_angle / f32::from(shot_count);
    let first_shot_angle = direction - (max_angle / 2.0);

    for i in 0..shot_count {
        let dir = f32::from(i).mul_add(spacing, first_shot_angle);
        shoot_enemy_bullet_fixed(
            commands,
            asset_server,
            sprite.clone(),
            bullet,
            enemy_pos,
            dir,
        );
    }
}

pub fn shoot_enemy_bullet_aimed_mult(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    player_pos: Vec3,
    enemy_pos: Vec3,
    shot_count: u8,
    max_angle: f32,
) {
    let dir = player_pos - enemy_pos;
    let dir = (dir.y).atan2(dir.x);

    shoot_enemy_bullet_fixed_mult(
        commands,
        asset_server,
        sprite,
        bullet,
        enemy_pos,
        dir,
        shot_count,
        max_angle,
    );
}

pub fn shoot_enemy_bullet_predictive_mult(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bullet: BulletStats,
    player_pos: Vec3,
    enemy_pos: Vec3,
    last_player_pos: Vec3,
    seconds_prediction: f32,
    player_speed: f32,
    shot_count: u8,
    max_angle: f32,
) {
    let move_dir = player_pos - last_player_pos;
    let proj_pos = player_pos + (move_dir.normalize_or_zero() * seconds_prediction * player_speed);

    shoot_enemy_bullet_aimed_mult(
        commands,
        asset_server,
        sprite,
        bullet,
        proj_pos,
        enemy_pos,
        shot_count,
        max_angle,
    );
}
