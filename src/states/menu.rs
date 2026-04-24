use super::leaderboard::leaderboard_menu_setup;
use super::{despawn_screen, GameState};
use bevy::{app::AppExit, prelude::*};

use super::menu_states::{
    class::{classes_menu_setup, manage_selected_class},
    skill::{ability_menu_setup, manage_selected_ability},
};

use crate::constants::BG_COLOR;
use crate::player::set_class_weapons;
use crate::{
    constants::{
        GAME_NAME, HOVERED_BUTTON, HOVERED_PRESSED_BUTTON, NORMAL_BUTTON, PRESSED_BUTTON,
        TEXT_COLOUR,
    },
    player::{abilities::AbilityChoice, set_class_choice, ClassChoice},
};

#[derive(Resource)]
pub struct MenuCameraExists(pub bool);

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .insert_resource(MenuCameraExists(false))
            // Game menu
            .add_systems(OnEnter(GameState::Menu), menu_setup)
            .add_systems(
                Update,
                (menu_action, button_system).run_if(in_state(GameState::Menu)),
            )
            // Main menu
            .add_systems(
                OnEnter(MenuState::Main),
                (spawn_camera_menu, main_menu_setup),
            )
            .add_systems(
                OnExit(MenuState::Main),
                (
                    despawn_screen::<OnMainMenu>,
                    set_class_choice,
                    set_class_weapons,
                ),
            )
            // Classes menu
            .add_systems(OnEnter(MenuState::Classes), classes_menu_setup)
            .add_systems(
                Update,
                setting_button::<ClassChoice>.run_if(in_state(MenuState::Classes)),
            )
            .add_systems(
                OnExit(MenuState::Classes),
                (despawn_screen::<OnClassSelection>, manage_selected_class),
            )
            // Abilities menu
            .add_systems(OnEnter(MenuState::Skills), ability_menu_setup)
            .add_systems(
                Update,
                setting_button::<AbilityChoice>.run_if(in_state(MenuState::Skills)),
            )
            .add_systems(
                OnExit(MenuState::Skills),
                (despawn_screen::<OnSkillsSelection>, manage_selected_ability),
            )
            // Leaderboard
            .add_systems(OnEnter(MenuState::Leaderboard), leaderboard_menu_setup)
            .add_systems(
                OnExit(MenuState::Leaderboard),
                despawn_screen::<OnLeaderboardMenu>,
            )
            .add_systems(OnEnter(MenuState::Disabled), despawn_screen::<MenuCamera>);
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Hash, States)]
enum MenuState {
    Main,
    Skills,
    Classes,
    Leaderboard,
    #[default]
    Disabled,
}

#[derive(Component)]
pub struct OnMainMenu;

#[derive(Component)]
pub struct OnLeaderboardMenu;

#[derive(Component)]
pub struct OnSkillsSelection;

#[derive(Component)]
pub struct OnClassSelection;

#[derive(Component)]
pub struct SelectedOption;

#[derive(Component)]
pub enum MenuButtonAction {
    Play,
    Classes,
    Abilities,
    BackToMainMenu,
    Leaderboard,
    Quit,
}

#[derive(Component)]
struct MenuCamera;

fn spawn_camera_menu(mut commands: Commands, mut exists: ResMut<MenuCameraExists>) {
    if !exists.0 {
        commands.spawn((Camera2d, MenuCamera));
    }
    exists.0 = true;
}

fn button_system(
    mut interaction_q: Query<
        (&Interaction, &mut BackgroundColor, Option<&SelectedOption>),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, mut colour, selected) in &mut interaction_q {
        *colour = match (*interaction, selected) {
            (Interaction::Pressed, _) | (Interaction::None, Some(_)) => PRESSED_BUTTON.into(),
            (Interaction::Hovered, Some(_)) => HOVERED_PRESSED_BUTTON.into(),
            (Interaction::Hovered, None) => HOVERED_BUTTON.into(),
            (Interaction::None, None) => NORMAL_BUTTON.into(),
        }
    }
}

fn setting_button<T: Resource + Component + PartialEq + Copy>(
    interaction_query: Query<(&Interaction, &T, Entity), (Changed<Interaction>, With<Button>)>,
    mut selected_query: Query<(Entity, &mut BackgroundColor), With<SelectedOption>>,
    mut commands: Commands,
    mut setting: ResMut<T>,
) {
    for (interaction, button_setting, entity) in &interaction_query {
        if *interaction == Interaction::Pressed && *setting != *button_setting {
            let (previous_button, mut previous_colour) = selected_query.single_mut().unwrap();
            *previous_colour = NORMAL_BUTTON.into();
            commands.entity(previous_button).remove::<SelectedOption>();
            commands.entity(entity).insert(SelectedOption);
            *setting = *button_setting;
        }
    }
}

fn menu_setup(mut menu_state: ResMut<NextState<MenuState>>) {
    menu_state.set(MenuState::Main);
}

fn main_menu_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");

    let button_node = Node {
        width: Val::Px(250.0),
        height: Val::Px(65.0),
        margin: UiRect::all(Val::Px(20.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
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
            OnMainMenu,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BG_COLOR),
                ))
                .with_children(|parent| {
                    // Game title
                    parent.spawn((
                        Text::new(GAME_NAME),
                        TextFont {
                            font: font.clone(),
                            font_size: 80.0,
                            ..default()
                        },
                        TextColor(TEXT_COLOUR),
                        Node {
                            margin: UiRect::all(Val::Px(50.0)),
                            ..default()
                        },
                    ));

                    // Play
                    parent
                        .spawn((Button, button_node.clone(), BackgroundColor(NORMAL_BUTTON), MenuButtonAction::Play))
                        .with_children(|parent| {
                            parent.spawn((Text::new("Play"), TextFont { font: font.clone(), font_size: 40.0, ..default() }, TextColor(TEXT_COLOUR)));
                        });

                    // Classes
                    parent
                        .spawn((Button, button_node.clone(), BackgroundColor(NORMAL_BUTTON), MenuButtonAction::Classes))
                        .with_children(|parent| {
                            parent.spawn((Text::new("Classes"), TextFont { font: font.clone(), font_size: 40.0, ..default() }, TextColor(TEXT_COLOUR)));
                        });

                    // Abilities
                    parent
                        .spawn((Button, button_node.clone(), BackgroundColor(NORMAL_BUTTON), MenuButtonAction::Abilities))
                        .with_children(|parent| {
                            parent.spawn((Text::new("Abilities"), TextFont { font: font.clone(), font_size: 40.0, ..default() }, TextColor(TEXT_COLOUR)));
                        });

                    // Leaderboard
                    parent
                        .spawn((Button, button_node.clone(), BackgroundColor(NORMAL_BUTTON), MenuButtonAction::Leaderboard))
                        .with_children(|parent| {
                            parent.spawn((Text::new("Leaderboard"), TextFont { font: font.clone(), font_size: 40.0, ..default() }, TextColor(TEXT_COLOUR)));
                        });

                    // Quit
                    parent
                        .spawn((Button, button_node, BackgroundColor(NORMAL_BUTTON), MenuButtonAction::Quit))
                        .with_children(|parent| {
                            parent.spawn((Text::new("Quit"), TextFont { font, font_size: 40.0, ..default() }, TextColor(TEXT_COLOUR)));
                        });
                });
        });
}

fn menu_action(
    interaction_query: Query<
        (&Interaction, &MenuButtonAction),
        (Changed<Interaction>, With<Button>),
    >,
    mut app_exit_events: MessageWriter<AppExit>,
    mut menu_state: ResMut<NextState<MenuState>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    for (interaction, menu_button_action) in &interaction_query {
        if *interaction == Interaction::Pressed {
            match menu_button_action {
                MenuButtonAction::Quit => {
                    app_exit_events.write(AppExit::Success);
                }
                MenuButtonAction::Play => {
                    game_state.set(GameState::Game);
                    menu_state.set(MenuState::Disabled);
                }
                MenuButtonAction::BackToMainMenu => menu_state.set(MenuState::Main),
                MenuButtonAction::Abilities => menu_state.set(MenuState::Skills),
                MenuButtonAction::Classes => menu_state.set(MenuState::Classes),
                MenuButtonAction::Leaderboard => menu_state.set(MenuState::Leaderboard),
            }
        }
    }
}
