use bevy::prelude::*;

use super::{leaderboard::GameStopwatch, GameState};
use crate::constants::{SCORE_FILE_PATH, TILE_SIZE};
use crate::player::{movement::PlayerPos, ClassChoice};
use crate::{constants::TEXT_COLOUR, player::abilities::AbilityChoice};
use serde::{Deserialize, Serialize};
use std::fs;

/// Transitions into the win screen upon reaching the required height.
pub fn win_screen_transition(
    player_pos: Res<PlayerPos>,
    mut game_state: ResMut<NextState<GameState>>,
    mut win_data: ResMut<WinData>,
    stopwatch: Res<GameStopwatch>,
    class: Res<ClassChoice>,
    ability: Res<AbilityChoice>,
) {
    // The end of the game is 264 tiles above the starting height.
    let win_height = TILE_SIZE * 264.0;
    if player_pos.0.y > win_height {
        *win_data = get_win_data(stopwatch, class, ability);
        game_state.set(GameState::Won);
    }
}

/// Contains data for when a player has won the game.
/// This data is what is displayed on the leaderboard.
#[derive(Resource, Serialize, Deserialize, PartialEq, Clone, Debug)]
pub struct WinData {
    /// The name of the class the player was playing.
    pub class: String,
    /// The name of the ability the player was using.
    pub ability: String,
    /// How long it took the player to beat the game.
    pub time: f32,
}

impl WinData {
    /// Converts time (seconds) to a `m:ss.cc` string.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn get_time_string(&self) -> String {
        let time = self.time;
        let seconds = time % 60.0;
        let minutes = ((time - seconds) / 60.0).round() as u64;
        format!("{minutes}:{seconds:.2}")
    }

    /// Converts time (seconds) to a `m:ss.ccccc` string with 5 decimal places.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn get_time_string_precise(&self) -> String {
        let time = self.time;
        let seconds = time % 60.0;
        let minutes = ((time - seconds) / 60.0).round() as u64;
        format!("{minutes}:{seconds:.5}")
    }
}

/// Builds a `WinData` from the current stopwatch, class, and ability.
fn get_win_data(
    stopwatch: Res<GameStopwatch>,
    class: Res<ClassChoice>,
    ability: Res<AbilityChoice>,
) -> WinData {
    let class_name = match *class {
        ClassChoice::Rogue => String::from("Rogue"),
        ClassChoice::Warrior => String::from("Warrior"),
        ClassChoice::Mage => String::from("Mage"),
        ClassChoice::Sniper => String::from("Sniper"),
    };

    let ability_name = match *ability {
        AbilityChoice::Iframe => String::from("Invulnerability"),
        AbilityChoice::Damaging => String::from("Damaging"),
        AbilityChoice::Heal => String::from("Heal"),
        AbilityChoice::Speedy => String::from("Speedy"),
    };

    WinData {
        class: class_name,
        ability: ability_name,
        time: stopwatch.0.elapsed_secs(),
    }
}

pub fn create_win_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    win_data: Res<WinData>,
) {
    let rank = store_score(win_data.clone());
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
                Text::new(format!(
                    "You won!\nYour Time: {}\nYour Rank: {}",
                    win_data.get_time_string(),
                    rank,
                )),
                TextFont {
                    font,
                    font_size: 60.0,
                    ..default()
                },
                TextColor(TEXT_COLOUR),
            ));
        });
}

/// Stores a score in the leaderboard file and returns the player's rank (1-indexed).
fn store_score(score: WinData) -> usize {
    if !std::path::Path::new(SCORE_FILE_PATH).exists() {
        fs::write(SCORE_FILE_PATH, b"").unwrap();
    }

    let contents = fs::read_to_string(SCORE_FILE_PATH).unwrap();
    let decoded = decode_scores(contents);

    if decoded.is_empty() {
        let data = serde_json::to_string(&vec![score]).unwrap();
        fs::write(SCORE_FILE_PATH, encode_scores(data)).unwrap();
        return 1;
    }

    let mut scores: Vec<WinData> = serde_json::from_str(&decoded).unwrap();
    scores.push(score.clone());

    // Scores are very unlikely to be exactly equal to 5 decimal places, so sort_unstable_by is safe.
    scores.sort_unstable_by(|a, b| a.time.partial_cmp(&b.time).unwrap());

    let rank = scores.iter().position(|x| x == &score).unwrap();

    let encoded = encode_scores(serde_json::to_string(&scores).unwrap());
    fs::write(SCORE_FILE_PATH, encoded).unwrap();

    rank + 1
}

/// Encodes a JSON string of scores to prevent easy manual editing.
pub fn encode_scores(scores: String) -> String {
    let bytes: Vec<String> = scores
        .into_bytes()
        .iter()
        .map(|b| (((u16::from(*b)) * 2) + 7).to_string())
        .collect();
    bytes.join("|")
}

/// Decodes a previously encoded score string.
#[allow(clippy::cast_possible_truncation)]
pub fn decode_scores(encoded_scores: String) -> String {
    if encoded_scores.is_empty() {
        return String::new();
    }

    let bytes: Vec<u8> = encoded_scores
        .split('|')
        .map(|c| ((c.parse::<u16>().unwrap() - 7) / 2) as u8)
        .collect();

    String::from_utf8(bytes).unwrap()
}
