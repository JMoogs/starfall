pub mod death;
pub mod leaderboard;
pub mod menu;
pub mod menu_states;
pub mod pause;
pub mod splash;
pub mod won;

use bevy::{prelude::*, time::Stopwatch};

use crate::player::Player;

use self::{leaderboard::GameStopwatch, won::WinData};

/// This enum represents the current state of the game.
/// The default state is set to the splash screen, as this is the state that is loaded upon entering the game.
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy, Default, States)]
pub enum GameState {
    Menu,
    Game,
    Paused,
    #[default]
    Splash,
    Died,
    Won,
}

/// Despawns everything on the screen with a given component.
fn despawn_screen<T: Component>(to_despawn: Query<Entity, With<T>>, mut commands: Commands) {
    for entity in &to_despawn {
        commands.entity(entity).despawn();
    }
}

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameStopwatch(Stopwatch::new()))
            .insert_resource(WinData {
                class: String::new(),
                ability: String::new(),
                time: 0.0,
            })
            .add_systems(
                Update,
                (
                    leaderboard::stopwatch_manager,
                    death::death_screen_transition,
                    won::win_screen_transition,
                )
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                OnEnter(GameState::Died),
                (death::create_death_screen, despawn_screen::<Player>), // Prevent camera ambiguity
            )
            .add_systems(
                OnEnter(GameState::Won),
                (won::create_win_screen, despawn_screen::<Player>),
            );
    }
}
