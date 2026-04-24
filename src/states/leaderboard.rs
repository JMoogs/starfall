use bevy::{prelude::*, time::Stopwatch};

use crate::constants::{BG_COLOR, NORMAL_BUTTON, SCORE_FILE_PATH, TEXT_COLOUR};
use std::fs;

use super::{
    menu::{MenuButtonAction, OnLeaderboardMenu},
    won::{decode_scores, WinData},
};

#[derive(Resource)]
pub struct GameStopwatch(pub Stopwatch);

pub fn stopwatch_manager(mut stopwatch: ResMut<GameStopwatch>, time: Res<Time>) {
    stopwatch.0.tick(time.delta());
}

pub fn get_leaderboard_string() -> String {
    if !std::path::Path::new(SCORE_FILE_PATH).exists() {
        return String::from("No scores so far.");
    }

    let contents = fs::read_to_string(SCORE_FILE_PATH).unwrap();
    let decoded = decode_scores(contents);

    if decoded.is_empty() {
        return String::from("No scores so far.");
    }

    let mut scores: Vec<WinData> = serde_json::from_str(&decoded).unwrap();

    if scores.is_empty() {
        return String::from("No scores so far.");
    }

    scores.sort_unstable_by(|a, b| b.time.partial_cmp(&a.time).unwrap());
    let mut scores_string = format!(
        "|{: <15}|{: <15}|{: <15}|{: <15}",
        "Rank", "Class", "Ability", "Time"
    );

    let max_row = if scores.len() < 10 { scores.len() } else { 10 };

    for i in 1..=max_row {
        let data = scores.pop().unwrap();
        let formatted_str = format!(
            "|{: <15}|{: <15}|{: <15}|{: <15}",
            i,
            data.class,
            data.ability,
            data.get_time_string_precise()
        );
        scores_string.push('\n');
        scores_string.push_str(&formatted_str);
    }

    scores_string
}

pub fn leaderboard_menu_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");
    let mono_font = asset_server.load("fonts/FiraMono-Bold.ttf");

    let button_node = Node {
        width: Val::Px(200.0),
        height: Val::Px(65.0),
        margin: UiRect::all(Val::Px(20.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        align_self: AlignSelf::Center,
        ..default()
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            OnLeaderboardMenu,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(BG_COLOR),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new(get_leaderboard_string()),
                        TextFont {
                            font: mono_font,
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(TEXT_COLOUR),
                    ));
                    parent
                        .spawn((
                            Button,
                            button_node,
                            BackgroundColor(NORMAL_BUTTON),
                            MenuButtonAction::BackToMainMenu,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Back"),
                                TextFont { font, font_size: 40.0, ..default() },
                                TextColor(TEXT_COLOUR),
                            ));
                        });
                });
        });
}
