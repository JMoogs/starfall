pub mod collision;
pub mod displacement_eq;
pub mod playerbullet;
pub mod travel;

use crate::{constants::TILE_SIZE, states::GameState};
use bevy::prelude::*;
use std::collections::HashSet;

/// The first of 3 testing weapons. Does the most damage.
#[cfg(feature = "testing_utils")]
pub const TEST_WEP_1: BulletStats = BulletStats {
    damage: 10000.0,
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: 1000.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

/// The second of 3 testing weapons. Does the second-most damage.
#[cfg(feature = "testing_utils")]
pub const TEST_WEP_2: BulletStats = BulletStats {
    damage: 5000.0,
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: 1000.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

/// The last of 3 testing weapons. Does the least damage.
#[cfg(feature = "testing_utils")]
pub const TEST_WEP_3: BulletStats = BulletStats {
    damage: 1000.0,
    fire_rate: 5.0,
    lifetime: 1.0,
    base_pos: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: 1000.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

// ROGUE WEAPONS
pub const ROGUE_DEFAULT_WEP: BulletStats = BulletStats {
    damage: 275.0,
    fire_rate: 6.0,
    lifetime: 0.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub const ROGUE_DAMAGE_WEP: BulletStats = BulletStats {
    damage: 275.0,
    fire_rate: 14.0,
    lifetime: 0.25,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub const ROGUE_PIERCE_WEP: BulletStats = BulletStats {
    damage: 600.0,
    fire_rate: 1.0,
    lifetime: 2.0,
    base_pos: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 4.0,
    terrain_collision: true,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

// Warrior
pub const WARRIOR_DEFAULT_WEP: BulletStats = BulletStats {
    damage: 500.0,
    fire_rate: 3.0,
    lifetime: 0.55,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub const WARRIOR_DAMAGE_WEP: BulletStats = BulletStats {
    damage: 1200.0,
    fire_rate: 0.6,
    lifetime: 5.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 50.0,
    height: 50.0,
};

pub const WARRIOR_PIERCE_WEP: BulletStats = BulletStats {
    damage: 350.0,
    fire_rate: 3.0,
    lifetime: 0.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 12.0,
    terrain_collision: true,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

// Mage
pub const MAGE_DEFAULT_WEP: BulletStats = BulletStats {
    damage: 130.0,
    fire_rate: 10.0,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub const MAGE_RAPID_WEP: BulletStats = BulletStats {
    damage: 75.0,
    fire_rate: 20.0,
    lifetime: 0.75,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 8.0,
    terrain_collision: true,
    entity_piercing: false,
    width: 76.8,
    height: 18.0,
};

pub const MAGE_PIERCE_WEP: BulletStats = BulletStats {
    damage: 90.0,
    fire_rate: 10.0,
    lifetime: 5.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 3.0,
    terrain_collision: false,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

// Sniper
pub const SNIPER_DEFAULT_WEP: BulletStats = BulletStats {
    damage: 2800.0,
    fire_rate: 0.4,
    lifetime: 0.5,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::const_velocity,
    displacement_mult: TILE_SIZE * 20.0,
    terrain_collision: true,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

pub const SNIPER_BOOMERANG_WEP: BulletStats = BulletStats {
    damage: 500.0,
    fire_rate: 2.0,
    lifetime: 1.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::boomerang,
    displacement_mult: TILE_SIZE * 20.0,
    terrain_collision: true,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

pub const SNIPER_ACCEL_WEP: BulletStats = BulletStats {
    damage: 4000.0,
    fire_rate: 0.3,
    lifetime: 8.0,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::accelerating_1,
    displacement_mult: TILE_SIZE * 20.0,
    terrain_collision: false,
    entity_piercing: true,
    width: 76.8,
    height: 18.0,
};

/// This is simple used to temporarily assign a weapon before the player picks a class.
// This weapon should never actually be used in game - that happening would be a bug.
const PLACEHOLDER_WEP: BulletStats = BulletStats {
    damage: 0.0,
    fire_rate: 0.1,
    lifetime: 0.1,
    base_pos: Vec3::ZERO,
    angle: 0.0,
    displacement: displacement_eq::stationary,
    displacement_mult: 0.0,
    terrain_collision: false,
    entity_piercing: false,
    width: 1.0,
    height: 1.0,
};

pub struct BulletPlugin;
impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(playerbullet::PlayerWeaponStats {
            sprite_path: String::from("sprites/bullets/default.png"),
            bullet: PLACEHOLDER_WEP,
        })
        .insert_resource(playerbullet::PlayerWeaponList {
            weapons: vec![(PLACEHOLDER_WEP, String::from("sprites/bullets/default.png"))],
            index: 0,
        })
        .add_systems(
            Update,
            (
                travel::set_bullet_timer,
                travel::despawn_timed_bullets,
                travel::move_bullets,
                playerbullet::update_player_bullet,
                collision::despawn_terrain_collide,
                collision::player_bullet_collision,
                collision::enemy_bullet_collision,
            )
                .run_if(in_state(GameState::Game)),
        );
    }
}

/// A function pointer points to a function of time that represents displacement.
/// If required, velocity and acceleration can be found using calculus.
type DisplacementEquation = fn(f32) -> f32;

/// The stats that a bullet requires.
#[derive(Component, Clone, Copy)]
pub struct BulletStats {
    /// The angle at which the bullet is travelling.
    pub angle: f32,
    /// The inital position of the bullet.
    pub base_pos: Vec3,
    /// See `DisplacementEquation`
    pub displacement: DisplacementEquation,
    /// A multipler for displacement (i.e. the constant 'k' in kf(t) )
    pub displacement_mult: f32,
    /// How many seconds the bullet will maximally last before despawning.
    pub lifetime: f32,
    /// How much damage being hit by the bullet will do.
    pub damage: f32,
    /// How many times the bullet may be fired per second. Only relevant for bullets shot by the player.
    pub fire_rate: f32,
    /// Whether or not the bullet collides with terrain.
    pub terrain_collision: bool,
    /// Whether or not a bullet pierces entitys. This only matters for the player.
    pub entity_piercing: bool,
    // The width of the bullet.
    pub width: f32,
    // The height of the bullet.
    pub height: f32,
}

impl BulletStats {
    /// Sets the damage of a bullet
    pub const fn with_damage(mut self, damage: f32) -> Self {
        self.damage = damage;
        self
    }

    /// Sets the displacement multiplier of a bullet
    pub const fn with_displacement_mult(mut self, mult: f32) -> Self {
        self.displacement_mult = mult;
        self
    }

    /// Sets the lifetime of a bullet
    pub const fn with_lifetime(mut self, lifetime: f32) -> Self {
        self.lifetime = lifetime;
        self
    }

    /// Sets the base position of a bullet
    pub const fn with_base_pos(mut self, pos: Vec3) -> Self {
        self.base_pos = pos;
        self
    }

    /// Sets the angle (in radians) of a bullet. Uses modular arithmetic to keep the angle in [-2PI, 2PI]
    pub fn with_angle(mut self, angle: f32) -> Self {
        let ang = if angle > std::f32::consts::PI * 2.0 {
            angle % (std::f32::consts::PI * 2.0)
        } else if angle < -std::f32::consts::PI * 2.0 {
            -(angle.abs() % (std::f32::consts::PI * 2.0))
        } else {
            angle
        };

        self.angle = ang;
        self
    }
}

/// A component containing a hashset with all the entities that have been collided into.
/// Used to prevent piercing bullets from hitting the same target multiple times.
#[derive(Component)]
pub struct EntitiesCollided(HashSet<Entity>);

/// A component added to bullets that are considered despawnable, i.e. they have collided or their lifetime has been elapsed.
#[derive(Component)]
pub struct Despawnable;

impl Default for BulletStats {
    fn default() -> Self {
        Self {
            damage: 100.0,
            fire_rate: 1.0,
            lifetime: 0.4,
            base_pos: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            displacement: displacement_eq::const_velocity,
            displacement_mult: 1000.0,
            angle: 0.0,
            terrain_collision: true,
            entity_piercing: false,
            width: 76.8,
            height: 18.0,
        }
    }
}
