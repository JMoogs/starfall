pub mod status;

use crate::{
    constants::{DEFAULT_HEIGHT, DEFAULT_WIDTH, TILE_SIZE},
    entities::health,
    states::GameState,
};
use bevy::prelude::*;

pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                status::invulnerable_manager,
                status::speedy_manager,
                status::silenced_manager,
                status::slowed_manager,
                status::damaging_manager,
            )
                .run_if(in_state(GameState::Game)),
        );
    }
}

/// This component determines the speed (in tiles per second) that an entity moves at.
#[derive(Component, Clone, Copy)]
pub struct Speed(pub f32);

impl Default for Speed {
    /// Default speed of 3 tiles per second
    fn default() -> Self {
        Self(TILE_SIZE * 3.0)
    }
}

/// This component determines the height of an entity (i.e. their height hitbox, not their sprite height)
#[derive(Component, Clone, Copy)]
pub struct Height(pub f32);

impl Height {
    pub const DEFAULT_F32: f32 = DEFAULT_HEIGHT;
}

impl Default for Height {
    /// Default height of (76.8/90) tiles. Equal to the player's height.
    fn default() -> Self {
        Self(Self::DEFAULT_F32)
    }
}

/// This component determines the width of an entity (i.e. their width hitbox, not their sprite width)
#[derive(Component, Clone, Copy)]
pub struct Width(pub f32);

impl Width {
    pub const DEFAULT_F32: f32 = DEFAULT_WIDTH;
}

impl Default for Width {
    /// Default width of (76.8/90) tiles. Equal to the player's width.
    fn default() -> Self {
        Self(Self::DEFAULT_F32)
    }
}

/// The health regeneration of an entity. This determines how much health they heal per second.
#[derive(Component, Clone, Copy)]
pub struct HealthRegen(pub f32);

impl Default for HealthRegen {
    /// Most enemeis do not regenerate health, and as such, the default value is 0.
    fn default() -> Self {
        Self(0.0)
    }
}

/// The mana regeneration of the player, determining how much mana is regained per second.
#[derive(Component, Clone, Copy)]
pub struct ManaRegen(pub f32);

impl Default for ManaRegen {
    /// This value is generally unused except at startup as it is replaced by each classes specific value.
    fn default() -> Self {
        Self(20.0)
    }
}

/// This bundle contains all the stats that all enemies + the player would have.
/// It is simple for convinience, equivalent to defining `type EntityStats = (Speed, Height, Width, Health, HealthRegen);` using bevy.

#[derive(Bundle, Clone, Copy, Default)]
pub struct EntityStats {
    pub speed: Speed,
    pub height: Height,
    pub width: Width,
    pub health: health::Health,
    pub regen: HealthRegen,
}
