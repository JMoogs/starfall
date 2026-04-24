use crate::constants::{GAME_NAME, TEXT_COLOUR};

use super::despawn_screen;
use super::GameState;

use bevy::prelude::*;

const SPLASH_TIME: f32 = 2.0;

#[derive(Resource)]
struct SplashTimer(Timer);

#[derive(Component)]
struct OnSplashScreen;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Splash), create_splash)
            .add_systems(Update, countdown.run_if(in_state(GameState::Splash)))
            .add_systems(OnExit(GameState::Splash), despawn_screen::<OnSplashScreen>);
    }
}

fn create_splash(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");

    commands.spawn((Camera2d, OnSplashScreen));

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
            OnSplashScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(GAME_NAME),
                TextFont {
                    font,
                    font_size: 80.0,
                    ..default()
                },
                TextColor(TEXT_COLOUR),
            ));
        });

    commands.insert_resource(SplashTimer(Timer::from_seconds(SPLASH_TIME, TimerMode::Once)));
}

fn countdown(
    mut game_state: ResMut<NextState<GameState>>,
    time: Res<Time>,
    mut timer: ResMut<SplashTimer>,
) {
    if timer.0.tick(time.delta()).is_finished() {
        game_state.set(GameState::Menu);
    }
}
