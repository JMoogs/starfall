pub mod abilities;
pub mod cursor;
pub mod mana;
pub mod movement;
pub mod shooting;
pub mod spawn;

#[cfg(feature = "testing_utils")]
use crate::bullet::{TEST_WEP_1, TEST_WEP_2, TEST_WEP_3};

use crate::bullet::playerbullet::{PlayerWeaponList, PlayerWeaponStats};
use crate::bullet::{
    MAGE_DEFAULT_WEP, MAGE_PIERCE_WEP, MAGE_RAPID_WEP, ROGUE_DAMAGE_WEP, ROGUE_DEFAULT_WEP,
    ROGUE_PIERCE_WEP, SNIPER_ACCEL_WEP, SNIPER_BOOMERANG_WEP, SNIPER_DEFAULT_WEP,
    WARRIOR_DAMAGE_WEP, WARRIOR_DEFAULT_WEP, WARRIOR_PIERCE_WEP,
};
use crate::constants::{ABILITY_CHOICE, TILE_SIZE};
use crate::entities::health::{self, Health};
use crate::states::pause::is_first_enter;
use crate::states::GameState;
use crate::stats::{self, ManaRegen, Speed};
use crate::{constants::PLAYER_SPEED, stats::HealthRegen};
use bevy::prelude::*;

use self::abilities::AbilityTimer;
use self::mana::Mana;
use self::movement::{LastPlayerPos, PlayerPos, PlayerSpeed};
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(cursor::CursorPosition::default())
            .insert_resource(PlayerPos::default())
            .insert_resource(LastPlayerPos::default())
            .insert_resource(PlayerSpeed::default())
            .insert_resource(shooting::AutoFire::default())
            .insert_resource(shooting::ShootTimer::default())
            .insert_resource(ClassChoice::default())
            // TODO: Rework this to be more efficient and work for a multitude of classes
            .insert_resource(PlayerStats(StatsAndManaBundle {
                stats: stats::EntityStats {
                    speed: stats::Speed(PLAYER_SPEED),
                    height: stats::Height(76.8),
                    width: stats::Width(76.8),
                    health: health::Health {
                        current: 1000.0,
                        max: 1000.0,
                    },
                    regen: HealthRegen(20.0),
                },
                mana: Mana::default(),
                mana_regen: ManaRegen::default(),
            }))
            .insert_resource(ABILITY_CHOICE)
            .insert_resource(AbilityTimer(Timer::from_seconds(0.1, TimerMode::Once)))
            .add_systems(
                Update,
                (
                    cursor::set_cursor_position,
                    movement::player_movement,
                    movement::keep_player_on_top,
                    shooting::player_shoot,
                    shooting::change_timer_amount,
                    shooting::toggle_auto_fire,
                    mana::update_mana_bar,
                    mana::apply_mp_regen,
                    abilities::player_ability,
                    spawn::adjust_camera_scope,
                )
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                OnEnter(GameState::Game),
                (spawn::spawn_player, shooting::set_initial_timer).run_if(is_first_enter()),
            );
    }
}

/// A Component uniquely identifying the player.
#[derive(Component)]
pub struct Player;

/// A resource complaining all of the player's current stats.
#[derive(Resource, Clone, Copy)]
pub struct PlayerStats(pub StatsAndManaBundle);

#[derive(Bundle, Clone, Copy)]
pub struct StatsAndManaBundle {
    stats: stats::EntityStats,
    mana: Mana,
    mana_regen: ManaRegen,
}

impl StatsAndManaBundle {
    pub fn rogue() -> Self {
        Self {
            stats: stats::EntityStats {
                speed: Speed(TILE_SIZE * 13.0),
                health: Health::new(1400.0),
                regen: HealthRegen(60.0),
                ..default()
            },
            mana: Mana::new(800.0),
            mana_regen: ManaRegen(30.0),
        }
    }

    pub fn warrior() -> Self {
        Self {
            stats: stats::EntityStats {
                speed: Speed(TILE_SIZE * 11.5),
                health: Health::new(2200.0),
                regen: HealthRegen(80.0),
                ..default()
            },
            mana: Mana::new(400.0),
            mana_regen: ManaRegen(20.0),
        }
    }

    pub fn mage() -> Self {
        Self {
            stats: stats::EntityStats {
                speed: Speed(TILE_SIZE * 10.0),
                health: Health::new(900.0),
                regen: HealthRegen(40.0),
                ..default()
            },
            mana: Mana::new(1300.0),
            mana_regen: ManaRegen(50.0),
        }
    }

    pub fn sniper() -> Self {
        Self {
            stats: stats::EntityStats {
                speed: Speed(TILE_SIZE * 8.0),
                health: Health::new(1050.0),
                regen: HealthRegen(50.0),
                ..default()
            },
            mana: Mana::new(300.0),
            mana_regen: ManaRegen(10.0),
        }
    }
}

/// A resource determining which class the player chose on the main menu.
/// Used for the win screen in addition to spawning the player with the correct class.
#[derive(Resource, Component, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClassChoice {
    #[default]
    Rogue,
    Warrior,
    Mage,
    Sniper,
}

/// Sets the class choice upon picking a class.
pub fn set_class_choice(choice: Res<ClassChoice>, mut stats: ResMut<PlayerStats>) {
    stats.0 = match *choice {
        ClassChoice::Rogue => StatsAndManaBundle::rogue(),
        ClassChoice::Warrior => StatsAndManaBundle::warrior(),
        ClassChoice::Mage => StatsAndManaBundle::mage(),
        ClassChoice::Sniper => StatsAndManaBundle::sniper(),
    }
}

/// After setting the class choice, this gives the correct weapons for the class.
pub fn set_class_weapons(
    choice: Res<ClassChoice>,
    mut weapons: ResMut<PlayerWeaponList>,
    mut current_wep: ResMut<PlayerWeaponStats>,
) {
    weapons.weapons = match *choice {
        ClassChoice::Rogue => {
            let weps = vec![
                (
                    ROGUE_DEFAULT_WEP,
                    String::from("sprites/bullets/default.png"),
                ),
                (
                    ROGUE_DAMAGE_WEP,
                    String::from("sprites/bullets/rebound.png"),
                ),
                (ROGUE_PIERCE_WEP, String::from("sprites/bullets/pierce.png")),
            ];
            current_wep.bullet = weps[0].0;
            current_wep.sprite_path = weps[0].1.clone();

            weps
        }
        ClassChoice::Warrior => {
            let weps = vec![
                (
                    WARRIOR_DEFAULT_WEP,
                    String::from("sprites/bullets/default.png"),
                ),
                (
                    WARRIOR_DAMAGE_WEP,
                    String::from("sprites/bullets/stationary.png"),
                ),
                (
                    WARRIOR_PIERCE_WEP,
                    String::from("sprites/bullets/pierce.png"),
                ),
            ];

            current_wep.bullet = weps[0].0;
            current_wep.sprite_path = weps[0].1.clone();

            weps
        }
        ClassChoice::Mage => {
            let weps = vec![
                (
                    MAGE_DEFAULT_WEP,
                    String::from("sprites/bullets/default.png"),
                ),
                (MAGE_RAPID_WEP, String::from("sprites/bullets/rebound.png")),
                (MAGE_PIERCE_WEP, String::from("sprites/bullets/pierce.png")),
            ];

            current_wep.bullet = weps[0].0;
            current_wep.sprite_path = weps[0].1.clone();

            weps
        }
        ClassChoice::Sniper => {
            let weps = vec![
                (
                    SNIPER_DEFAULT_WEP,
                    String::from("sprites/bullets/default.png"),
                ),
                (
                    SNIPER_BOOMERANG_WEP,
                    String::from("sprites/bullets/rebound.png"),
                ),
                (SNIPER_ACCEL_WEP, String::from("sprites/bullets/pierce.png")),
            ];

            current_wep.bullet = weps[0].0;
            current_wep.sprite_path = weps[0].1.clone();

            weps
        }
    };

    // Give the test weapons if running in a test build.
    #[cfg(feature = "testing_utils")]
    for testing_wep in [TEST_WEP_1, TEST_WEP_2, TEST_WEP_3] {
        weapons
            .weapons
            .push((testing_wep, String::from("sprites/bullets/test_wep.png")));
    }
}
