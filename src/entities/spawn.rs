use crate::entities::{enemies, health};
use bevy::prelude::*;

use super::enemies::HpHeight;
use crate::entities;

pub fn spawn_enemy<T: Bundle + HpHeight>(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    sprite: String,
    bundle: T,
    spawn_loc: Transform,
) {
    commands
        .spawn((
            spawn_loc,
            Visibility::default(),
            bundle,
            entities::Enemy,
        ))
        // Sprite
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(sprite)),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(0.4)),
            ));
        })
        // Health bar
        .with_children(|parent| {
            parent
                .spawn((
                    Sprite::from_image(asset_server.load("health/health.png")),
                    Transform::from_xyz(
                        0.0,
                        <T as enemies::HpHeight>::get_hp_y_offset(),
                        0.0,
                    )
                    .with_scale(Vec3::splat(0.4)),
                    health::HPBarFull,
                ))
                .with_children(|parent2| {
                    parent2.spawn((
                        Sprite::from_image(asset_server.load("health/health_full.png")),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        health::HPBarChange,
                    ));
                });
        });
}
