// The plan is to migrate anything that may be configured to here.

// MENU SCREEN
use bevy::prelude::*;

/// The name of the game
pub const GAME_NAME: &str = "Starfall";

/// The background colour for any menus
pub const BG_COLOR: Color = Color::srgb(0.47, 0.04, 0.04);
/// The default text colour
pub const TEXT_COLOUR: Color = Color::srgb(1.0, 1.0, 1.0);
/// The color of a button that isn't being hovered or pressed
pub const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
/// The color of a button that's being hovered
pub const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
/// The color of a button that's hovered and being pressed
pub const HOVERED_PRESSED_BUTTON: Color = Color::srgb(0.25, 0.65, 0.25);
/// The color of a button that's pressed and not hovered
pub const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

// MISC

/// The relative path from the exe file to the score file.
// Maybe avoid using .txt (?) it gives the impression that the file is editable
pub const SCORE_FILE_PATH: &str = "scores.txt";

/// PI / 15
pub const FRAC_PI_15: f32 = std::f32::consts::PI / 15.0;

/// The size (in pixels) of a tile
pub const TILE_SIZE: f32 = 90.0;
/// The size (in pixels) of half a tile
pub const HALF_TILE_SIZE: f32 = TILE_SIZE / 2.0;
/// The size (in pixels) of a quarter of a tile
pub const QUARTER_TILE_SIZE: f32 = TILE_SIZE / 4.0;

/// The default height of an entity. Note that some calculations only take this into account, and not DEFAULT_WIDTH
pub const DEFAULT_HEIGHT: f32 = 76.8;
/// The default width of an entity
pub const DEFAULT_WIDTH: f32 = 76.8;

/// Default player speed - generally unused but required for instantiation
pub const PLAYER_SPEED: f32 = TILE_SIZE * 8.0;

/// The width of HP bars
pub const HP_BAR_WIDTH: f32 = 184.0;

/// The time between shots given a fire rate of 100%
pub const DEFAULT_SHOOT_TIMER_LENGTH: f32 = 1.0;
// ABILITIES
use crate::player::abilities::AbilityChoice;

/// An the default ability choice: it's heal as the top menu option is heal
pub const ABILITY_CHOICE: AbilityChoice = AbilityChoice::Heal;

/// The mana cost of the speedy ability
pub const SPEEDY_MANA_COST: f32 = 200.0;
/// The duration of the speedy ability
pub const SPEEDY_DURATION: f32 = 4.0;

/// The mana cost of the invulnerable ability
pub const INVULNERABLE_MANA_COST: f32 = 300.0;
/// The duration of the invulnerable ability
pub const INVULNERABLE_DURATION: f32 = 1.5;

/// The mana cost of the heal ability
pub const HEAL_MANA_COST: f32 = 250.0;
/// The duration of the heal ability
pub const HEAL_HEAL_AMOUNT: f32 = 400.0;

/// The mana cost of the damaging ability
pub const DAMAGING_MANA_COST: f32 = 250.0;
/// The duration of the damaging ability
pub const DAMAGING_DURATION: f32 = 2.0;
