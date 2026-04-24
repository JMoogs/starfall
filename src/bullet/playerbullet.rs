use crate::bullet::{BulletStats, EntitiesCollided};
use crate::player::{cursor::CursorPosition, movement::PlayerPos};
use bevy::prelude::*;
use std::collections::HashSet;

#[derive(Component)]
pub struct PlayerBullet;

#[derive(Resource)]
pub struct PlayerWeaponStats {
    pub bullet: BulletStats,
    pub sprite_path: String,
}

/// A list of all weapons available to the player, with the currently active index.
#[derive(Resource)]
pub struct PlayerWeaponList {
    pub weapons: Vec<(BulletStats, String)>,
    pub index: usize,
}

/// Cycles through the player's weapon list with Q (backward) and E (forward).
pub fn update_player_bullet(
    mut weps: ResMut<PlayerWeaponList>,
    mut current_wep: ResMut<PlayerWeaponStats>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    // Cycle forwards
    if keyboard_input.just_pressed(KeyCode::KeyE) {
        let max_idx = weps.weapons.len() - 1;
        weps.index = if weps.index + 1 > max_idx {
            0
        } else {
            weps.index + 1
        };

        current_wep.bullet = weps.weapons[weps.index].0;
        current_wep.sprite_path = weps.weapons[weps.index].1.clone();
    }
    // Cycle backwards
    if keyboard_input.just_pressed(KeyCode::KeyQ) {
        let max_idx = weps.weapons.len() - 1;
        weps.index = if weps.index == 0 {
            max_idx
        } else {
            weps.index - 1
        };

        current_wep.bullet = weps.weapons[weps.index].0;
        current_wep.sprite_path = weps.weapons[weps.index].1.clone();
    }
}

pub fn shoot_player_bullet(
    mut commands: Commands,
    cursor_pos: Res<CursorPosition>,
    asset_server: Res<AssetServer>,
    p_bullet_res: Res<PlayerWeaponStats>,
    player_pos: Res<PlayerPos>,
) {
    let direction = cursor_pos.direction_from_center_rads;

    let bullet_pos_x = (p_bullet_res.bullet.width / 2.0).mul_add(direction.cos(), player_pos.0.x);
    let bullet_pos_y = (p_bullet_res.bullet.height / 2.0).mul_add(direction.sin(), player_pos.0.y);

    commands.spawn((
        Sprite::from_image(asset_server.load(p_bullet_res.sprite_path.clone())),
        Transform::from_xyz(bullet_pos_x, bullet_pos_y, 37.5)
            .with_scale(Vec3::splat(0.4))
            .with_rotation(Quat::from_rotation_z(cursor_pos.direction_from_center_rads)),
        PlayerBullet,
        p_bullet_res
            .bullet
            .with_base_pos(player_pos.0)
            .with_angle(direction),
        EntitiesCollided(HashSet::new()),
    ));
}
