use bevy::prelude::*;

use crate::{
    constants::{
        DAMAGING_DURATION, DAMAGING_MANA_COST, HEAL_HEAL_AMOUNT, HEAL_MANA_COST,
        INVULNERABLE_DURATION, INVULNERABLE_MANA_COST, SPEEDY_DURATION, SPEEDY_MANA_COST,
    },
    entities::health::Health,
    stats::status::{Damaging, Invulnerable, Silenced, Speedy},
};

use super::{mana::Mana, Player};

#[derive(Resource, Clone, Copy, Component, PartialEq, Eq)]
pub enum AbilityChoice {
    Iframe,
    Speedy,
    Heal,
    Damaging,
}

#[derive(Resource)]
pub struct AbilityTimer(pub Timer);

pub fn player_ability(
    mut commands: Commands,
    time: Res<Time>,
    mut keyboard_input: ResMut<ButtonInput<KeyCode>>,
    mut ability_timer: ResMut<AbilityTimer>,
    ability_choice: Res<AbilityChoice>,
    mut player_query: Query<
        (
            Entity,
            &mut Health,
            &mut Mana,
            Option<&mut Silenced>,
            Option<&mut Speedy>,
            Option<&mut Invulnerable>,
            Option<&mut Damaging>,
        ),
        With<Player>,
    >,
) {
    ability_timer.0.tick(time.delta());

    if keyboard_input.clear_just_pressed(KeyCode::Space) && ability_timer.0.is_finished() {
        if let Ok((
            entity,
            mut health,
            mut mana,
            silenced_state,
            speedy_state,
            invulnerable_state,
            damaging_state,
        )) = player_query.single_mut()
        {
            if silenced_state.is_some() {
                return;
            }
            match *ability_choice {
                AbilityChoice::Iframe => {
                    if mana.current < INVULNERABLE_MANA_COST {
                        return;
                    }

                    mana.current -= INVULNERABLE_MANA_COST;

                    if let Some(mut invulnerable) = invulnerable_state {
                        invulnerable.0.reset();
                    } else {
                        commands
                            .entity(entity)
                            .insert(Invulnerable(Timer::from_seconds(
                                INVULNERABLE_DURATION,
                                TimerMode::Once,
                            )));
                    }
                }
                AbilityChoice::Speedy => {
                    if mana.current < SPEEDY_MANA_COST {
                        return;
                    }

                    mana.current -= SPEEDY_MANA_COST;
                    if let Some(mut speedy) = speedy_state {
                        speedy.0.reset();
                    } else {
                        commands.entity(entity).insert(Speedy(Timer::from_seconds(
                            SPEEDY_DURATION,
                            TimerMode::Once,
                        )));
                    }
                }
                AbilityChoice::Heal => {
                    if mana.current < HEAL_MANA_COST {
                        return;
                    }

                    mana.current -= HEAL_MANA_COST;
                    health.current += HEAL_HEAL_AMOUNT;
                    if health.current > health.max {
                        health.current = health.max;
                    }
                }
                AbilityChoice::Damaging => {
                    if mana.current < DAMAGING_MANA_COST {
                        return;
                    }

                    mana.current -= DAMAGING_MANA_COST;
                    if let Some(mut damaging) = damaging_state {
                        damaging.0.reset();
                    } else {
                        commands.entity(entity).insert(Damaging(Timer::from_seconds(
                            DAMAGING_DURATION,
                            TimerMode::Once,
                        )));
                    }
                }
            }
        }

        ability_timer.0.reset();
    }
}
