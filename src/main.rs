// Prevent the debug window from popping up by default when running in windows.
#![windows_subsystem = "windows"]
#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
// Most of these are difficult to fix using bevy, so they're allowed for now.
#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::module_name_repetitions,
    clippy::needless_pass_by_value,
    clippy::too_many_lines
)]

mod bullet;
mod constants;
mod entities;
mod helpers;
mod map;
mod player;
mod states;
mod stats;

// When running a testing build (which compiles with the bevy_inspector_egui crate),
// we include the world inspector, which allows the viewing of different components for debuging purposes.
#[cfg(feature = "testing_utils")]
use bevy_inspector_egui::quick::WorldInspectorPlugin;

use crate::map::Collide;
use bevy::prelude::*;
use bevy::window::PresentMode;
fn main() {
    #[cfg(not(feature = "testing_utils"))]
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Starfall".into(),
                // With Vsync, mouse polling rate above 500Hz causes frame drops
                // Vsync causes frame drops when the mouse polling rate is significantly above 500Hz.
                // This seems to be an issue with bevy, so for now, ensure to run the game without Vsync
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_state::<states::GameState>()
        .add_plugins((
            states::splash::SplashPlugin,
            states::menu::MenuPlugin,
            states::pause::PausePlugin,
            entities::EntityPlugin,
            entities::enemies::EnemyPlugin,
            entities::bosses::BossPlugin,
            map::MapPlugin,
            stats::StatsPlugin,
            player::PlayerPlugin,
            bullet::BulletPlugin,
            states::StatePlugin,
        ))
        .run();

    // When in testing mode, additionally include the world inspector plugin. Otherwise the same.
    #[cfg(feature = "testing_utils")]
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Starfall".into(),
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_state::<states::GameState>()
        .add_plugins((
            states::splash::SplashPlugin,
            states::menu::MenuPlugin,
            states::pause::PausePlugin,
            entities::EntityPlugin,
            entities::enemies::EnemyPlugin,
            entities::bosses::BossPlugin,
            map::MapPlugin,
            stats::StatsPlugin,
            player::PlayerPlugin,
            bullet::BulletPlugin,
            states::StatePlugin,
        ))
        .add_plugins(WorldInspectorPlugin::new())
        .run();
}
