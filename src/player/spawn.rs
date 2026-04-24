use crate::constants::TILE_SIZE;
use crate::entities::health;
use crate::player::{Player, PlayerStats};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};

use super::{mana, ClassChoice};

#[cfg(feature = "testing_utils")]
use crate::stats::status::{Invulnerable, Speedy};

#[derive(Component)]
pub struct PlayerCamera;

/// Spawns the player at the map start position.
/// The camera follows the player via the parent-child relationship.
pub fn spawn_player(
    mut commands: Commands,
    window_query: Query<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
    stats: Res<PlayerStats>,
    class: Res<ClassChoice>,
) {
    let sprite_path = match *class {
        ClassChoice::Mage => "sprites/player_mage.png",
        ClassChoice::Rogue => "sprites/player_rogue.png",
        ClassChoice::Sniper => "sprites/player_sniper.png",
        ClassChoice::Warrior => "sprites/player_warrior.png",
    };

    let window = window_query.single().unwrap();
    let camera_scale = 1440.0 / window.height();

    commands
        .spawn((
            Transform::from_xyz(TILE_SIZE * 80.0, TILE_SIZE * 26.0, 500.0),
            Visibility::default(),
            Player,
            stats.0,
            #[cfg(feature = "testing_utils")]
            Invulnerable(Timer::from_seconds(86_400.0, TimerMode::Once)),
            #[cfg(feature = "testing_utils")]
            Speedy(Timer::from_seconds(86_400.0, TimerMode::Once)),
        ))
        // Player sprite
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(sprite_path)),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::ONE * 0.4),
            ));
        })
        // Camera
        .with_children(|parent| {
            parent.spawn((
                Camera2d,
                Projection::Orthographic(OrthographicProjection {
                    scale: camera_scale,
                    ..OrthographicProjection::default_2d()
                }),
                Transform::from_xyz(0.0, 0.0, 300.0),
                PlayerCamera,
            ));
        })
        // Health bar
        .with_children(|parent| {
            parent
                .spawn((
                    Sprite::from_image(asset_server.load("health/health.png")),
                    Transform::from_xyz(0.0, -50.0, 0.0).with_scale(Vec3::ONE * 0.4),
                    health::HPBarFull,
                ))
                .with_children(|parent2| {
                    parent2.spawn((
                        Sprite::from_image(asset_server.load("health/health_full.png")),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        health::HPBarChange,
                    ));
                });
        })
        // Mana bar
        .with_children(|parent| {
            parent
                .spawn((
                    Sprite::from_image(asset_server.load("health/health.png")),
                    // 15 units below the health bar
                    Transform::from_xyz(0.0, -65.0, 0.0).with_scale(Vec3::ONE * 0.4),
                ))
                .with_children(|parent2| {
                    parent2.spawn((
                        Sprite::from_image(asset_server.load("health/mana_full.png")),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        mana::MPBarChange,
                    ));
                });
        });
}

/// Adjusts the camera's orthographic scale when the window is resized.
/// Scale is 1 at 1440p height and proportionally larger/smaller for other sizes.
pub fn adjust_camera_scope(
    mut resize_reader: MessageReader<WindowResized>,
    mut camera_q: Query<&mut Projection, With<PlayerCamera>>,
) {
    if let Ok(mut projection) = camera_q.single_mut() {
        if let Projection::Orthographic(ref mut proj) = *projection {
            for window in resize_reader.read() {
                let scale = window.height / 1440.0;
                proj.scale = 1.0 / scale;
            }
        }
    }
}
