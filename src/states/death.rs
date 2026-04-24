use bevy::prelude::*;

use crate::{constants::TEXT_COLOUR, entities::health::Health, player::Player};

use super::GameState;

/// Transitions to the death screen when the player's health drops to zero.
pub fn death_screen_transition(
    player_q: Query<&Health, With<Player>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    if let Ok(health) = player_q.single() {
        if health.current < 0.0 {
            game_state.set(GameState::Died);
        }
    }
}

pub fn create_death_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");

    commands.spawn(Camera2d);

    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("You died."),
                TextFont {
                    font,
                    font_size: 80.0,
                    ..default()
                },
                TextColor(TEXT_COLOUR),
            ));
        });
}
