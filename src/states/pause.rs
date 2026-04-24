use bevy::prelude::*;

use crate::constants::TEXT_COLOUR;

use super::{despawn_screen, GameState};

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnteredGameState(false))
            .add_systems(Update, unpause.run_if(in_state(GameState::Paused)))
            .add_systems(Update, pause.run_if(in_state(GameState::Game)))
            .add_systems(OnEnter(GameState::Paused), create_pause_screen)
            .add_systems(OnExit(GameState::Paused), despawn_screen::<OnPauseScreen>)
            .add_systems(
                OnEnter(GameState::Game),
                initial_game_state_enter_check
                    .after(crate::map::create_map)
                    .after(crate::player::spawn::spawn_player),
            );
    }
}

#[derive(Component)]
pub struct OnPauseScreen;

pub fn pause(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        game_state.set(GameState::Paused);
    }
}

pub fn unpause(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        game_state.set(GameState::Game);
    }
}

#[derive(Resource)]
pub struct EnteredGameState(pub bool);

pub fn initial_game_state_enter_check(mut entered: ResMut<EnteredGameState>) {
    entered.0 = true;
}

fn create_pause_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");

    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: Val::Percent(100.0),
                ..default()
            },
            OnPauseScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUSED"),
                TextFont {
                    font,
                    font_size: 300.0,
                    ..default()
                },
                TextColor(TEXT_COLOUR),
            ));
        });
}

/// Returns a condition that is true only on the very first `OnEnter(GameState::Game)` event.
/// Use for systems that should run at game start but not on subsequent re-entries.
pub fn is_first_enter() -> impl Fn(Res<EnteredGameState>) -> bool {
    move |entered: Res<EnteredGameState>| !entered.0
}
