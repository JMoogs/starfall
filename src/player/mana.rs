use crate::{constants::HP_BAR_WIDTH, player::Player, stats::ManaRegen};

use bevy::prelude::*;

/// A component determining the player's current and max mana values.
#[derive(Component, Clone, Copy)]
pub struct Mana {
    pub current: f32,
    pub max: f32,
}

impl Mana {
    pub const fn new(val: f32) -> Self {
        Self {
            current: val,
            max: val,
        }
    }
}

#[derive(Component)]
pub struct MPBarChange;

impl Default for Mana {
    fn default() -> Self {
        Self {
            current: 500.0,
            max: 500.0,
        }
    }
}

// Update the player's mana bar visuals as they use or regenerate mana.
pub fn update_mana_bar(
    mana_q: Query<&mut Mana, (Changed<Mana>, With<Player>)>,
    mut mana_update_q: Query<&mut Transform, With<MPBarChange>>,
) {
    if let Ok(mut transform) = mana_update_q.single_mut() {
        if let Ok(mana) = mana_q.single() {
            // The percentage of the bar filled is equal to current mana / max mana.
            let scale = mana.current / mana.max;
            transform.scale.x = scale;

            // Shift the bar leftwards, so that decreases in the bar are relegated to the right side, instead of having the bar decrease equally on both sides.
            let shift = -((HP_BAR_WIDTH / 2.0) * (1.0 - scale));
            transform.translation.x = shift;
        }
    }
}

// Regenerate the player's mana.
pub fn apply_mp_regen(time: Res<Time>, mut regen_q: Query<(&mut Mana, &ManaRegen), With<Player>>) {
    if let Ok((mut mp, regen)) = regen_q.single_mut() {
        mp.current += regen.0 * time.delta_secs();
        // If the mana has exceeded the cap, adjust it back down to the cap.
        if mp.current > mp.max {
            mp.current = mp.max;
        }
    }
}
