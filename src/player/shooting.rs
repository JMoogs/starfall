use crate::bullet::playerbullet::{self, PlayerWeaponStats};
use crate::constants::DEFAULT_SHOOT_TIMER_LENGTH;
use crate::player::{cursor::CursorPosition, PlayerPos};
use bevy::prelude::*;
use std::time::Duration;

// For testing? Maybe permanent idk
// The minimum amount of time between shots.
#[derive(Resource)]
pub struct ShootTimer(pub Timer);

impl Default for ShootTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            DEFAULT_SHOOT_TIMER_LENGTH,
            TimerMode::Once,
        ))
    }
}

// May need to be updated if the default weapon doesn't have an 100% fire rate
pub fn change_timer_amount(mut timer: ResMut<ShootTimer>, wep: Res<PlayerWeaponStats>) {
    if wep.is_changed() {
        // The timer needs to get longer if fire rate < 1 therefore division
        let new_time = DEFAULT_SHOOT_TIMER_LENGTH / wep.bullet.fire_rate;
        timer.0 = Timer::new(Duration::from_secs_f32(new_time), TimerMode::Once);
    }
}

pub fn set_initial_timer(mut timer: ResMut<ShootTimer>, wep: Res<PlayerWeaponStats>) {
    let new_time = DEFAULT_SHOOT_TIMER_LENGTH / wep.bullet.fire_rate;
    timer.0 = Timer::new(Duration::from_secs_f32(new_time), TimerMode::Once);
}

#[derive(Resource, Default)]
// defaults to false
pub struct AutoFire(pub bool);

// TODO: The timer length should be derived based on the player's attack speed

// Shoots when timer is at 0 and left mouse is clicked.
// Arguments are passed to a function, and not actually generally used.
// TODO: Add an autofire option with a resource as a toggle

pub fn toggle_auto_fire(
    mut auto_toggle: ResMut<AutoFire>,
    mut keyboard_input: ResMut<ButtonInput<KeyCode>>,
) {
    if keyboard_input.clear_just_pressed(KeyCode::KeyC) {
        auto_toggle.0 = !auto_toggle.0;
    }
}

pub fn player_shoot(
    commands: Commands,
    mouse_click_input: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut shoot_timer: ResMut<ShootTimer>,
    cursor_pos: Res<CursorPosition>,
    asset_server: Res<AssetServer>,
    auto_fire: Res<AutoFire>,
    p_bullet_res: Res<playerbullet::PlayerWeaponStats>,
    player_pos: Res<PlayerPos>,
) {
    shoot_timer.0.tick(time.delta());

    if (mouse_click_input.pressed(MouseButton::Left) || auto_fire.0) && shoot_timer.0.is_finished() {
        shoot_timer.0.reset();
        playerbullet::shoot_player_bullet(
            commands,
            cursor_pos,
            asset_server,
            p_bullet_res,
            player_pos,
        );
    }
}
