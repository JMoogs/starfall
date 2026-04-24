use bevy::prelude::*;

// Given a name and a component, this macro automatically creates a function
// that removes the status effect when the timer runs out.
macro_rules! create_timer_manager {
    ($name:tt, $x:ty) => {
        pub fn $name(
            mut commands: Commands,
            time: Res<Time>,
            mut timer_q: Query<(Entity, &mut $x)>,
        ) {
            for (entity, mut timer_component) in timer_q.iter_mut() {
                timer_component.0.tick(time.delta());

                if timer_component.0.is_finished() {
                    commands.entity(entity).remove::<$x>();
                }
            }
        }
    };
}

/// A component representing whether an enemy may be damaged or not
// Implemented on bullet collision logic
#[derive(Component)]
pub struct Invulnerable(pub Timer);
create_timer_manager!(invulnerable_manager, Invulnerable);

/// A component representing a speed increase on a player
// Implemented on movement
#[derive(Component)]
pub struct Speedy(pub Timer);
create_timer_manager!(speedy_manager, Speedy);

/// A component representing a slow on a player
// Implemented on movement
#[derive(Component)]
pub struct Slowed(pub Timer);
create_timer_manager!(slowed_manager, Slowed);

/// A component representing the ability of a player to use their ability
// Implemented on ability usage
#[derive(Component)]
pub struct Silenced(pub Timer);
create_timer_manager!(silenced_manager, Silenced);

/// A component represeting a damage increase for a player
// Implemented on bullets
#[derive(Component)]
pub struct Damaging(pub Timer);
create_timer_manager!(damaging_manager, Damaging);
