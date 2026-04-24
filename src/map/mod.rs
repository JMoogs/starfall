pub mod activity;

use crate::{
    constants::{HALF_TILE_SIZE, TILE_SIZE},
    entities::{
        bosses::{boss1::Boss1ID, boss2::Boss2ID, boss3::Boss3ID, boss4::Boss4ID},
        enemies,
    },
    player::movement::PlayerPos,
    states::{pause::is_first_enter, GameState},
};
use bevy::prelude::*;
use bevy_ecs_ldtk::prelude::*;

pub struct MapPlugin;
impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                activity::add_active_terrain,
                activity::remove_active_terrain,
                add_new_tiles,
                spawn_enemies,
            )
                .run_if(in_state(GameState::Game)),
        )
        .add_plugins(LdtkPlugin)
        .insert_resource(LevelSelection::index(0))
        .insert_resource(LdtkSettings {
            level_background: LevelBackground::Nonexistent,
            ..default()
        })
        .insert_resource(WallsCreated([false; 4]))
        .add_systems(
            OnEnter(GameState::Game),
            (create_map).run_if(is_first_enter()),
        )
        // Removers
        .add_systems(
            Update,
            (
                switch1_remover,
                boss1_remover,
                switch2_remover,
                boss2_remover,
                boss3_remover,
                boss4_remover,
            )
                .run_if(in_state(GameState::Game)),
        )
        // Creators
        .add_systems(
            Update,
            (boss1_creator, boss2_creator, boss3_creator, boss4_creator)
                .run_if(in_state(GameState::Game)),
        );
    }
}

/// A component that determines whether an entity (normally terrain) has collision.
///
/// The size field determines the size of the collision square. Only square tiles are currently supported.
#[derive(Component)]
pub struct Collide {
    pub size: f32,
}

/// Spawns the LDTK world map.
pub fn create_map(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(LdtkWorldBundle {
        ldtk_handle: asset_server.load("real_map.ldtk").into(),
        ..Default::default()
    });
}

/// Components that need to be killed to open boss 1's door.
#[derive(Component)]
pub struct Switch1;

/// Component for the wall to open for boss 1.
#[derive(Component)]
struct Switch1Wall;

/// Component for the wall that closes upon entering boss 1's room.
#[derive(Component)]
struct BossEnterWall1;

/// Component for the wall that opens upon defeating boss 1.
#[derive(Component)]
struct BossDefeatWall1;

/// Components that need to be killed to open boss 2's door.
#[derive(Component)]
pub struct Switch2;

/// Component for the wall to open for boss 2.
#[derive(Component)]
struct Switch2Wall;

/// Component for the wall that closes upon entering boss 2's room.
#[derive(Component)]
struct BossEnterWall2;

/// Component for the wall that opens upon defeating boss 2.
#[derive(Component)]
struct BossDefeatWall2;

/// Component for the wall that closes upon entering boss 3's room.
#[derive(Component)]
struct BossEnterWall3;

/// Component for the wall that opens upon defeating boss 3.
#[derive(Component)]
struct BossDefeatWall3;

/// Component for the wall that closes upon entering boss 4's room.
#[derive(Component)]
struct BossEnterWall4;

/// Component for the wall that opens upon defeating boss 4.
#[derive(Component)]
struct BossDefeatWall4;

/// Adds components to any tiles newly added by LDTK.
fn add_new_tiles(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut tile_q: Query<(Entity, &mut Transform, &IntGridCell), Added<IntGridCell>>,
) {
    for (entity, mut transform, grid_cell) in tile_q.iter_mut() {
        // Walls should render above all other entities.
        transform.translation.z += 5.0;
        match grid_cell.value {
            // Solid terrain collision
            1 => {
                transform.translation.x += HALF_TILE_SIZE;
                transform.translation.y += HALF_TILE_SIZE;
                commands.entity(entity).insert(Collide { size: TILE_SIZE });
            }
            // Walls removed when defeating boss 1
            2 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile1.png")),
                    *transform,
                    BossDefeatWall1,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((BossDefeatWall1, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls removed by destroying switch1
            3 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile1.png")),
                    *transform,
                    Switch1Wall,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((Switch1Wall, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls removed by destroying switch2
            4 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile1.png")),
                    *transform,
                    Switch2Wall,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((Switch2Wall, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls removed when defeating boss 2
            5 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile2.png")),
                    *transform,
                    BossDefeatWall2,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((BossDefeatWall2, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls removed when defeating boss 3
            6 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile3.png")),
                    *transform,
                    BossDefeatWall3,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((BossDefeatWall3, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls removed when defeating boss 4
            7 => {
                commands.entity(entity).insert((
                    Sprite::from_image(asset_server.load("wall_tiles/walltile4.png")),
                    *transform,
                    BossDefeatWall4,
                ));
                let mut new_trans = *transform;
                new_trans.translation.x += HALF_TILE_SIZE;
                new_trans.translation.y += HALF_TILE_SIZE;
                commands.spawn((BossDefeatWall4, Collide { size: TILE_SIZE }, new_trans));
            }
            // Walls that appear when entering boss rooms
            8 => { commands.entity(entity).insert(BossEnterWall1); }
            9 => { commands.entity(entity).insert(BossEnterWall2); }
            10 => { commands.entity(entity).insert(BossEnterWall3); }
            11 => { commands.entity(entity).insert(BossEnterWall4); }
            // Other tiles are purely cosmetic.
            _ => continue,
        };
    }
}

/// Spawns any entities that LDTK has added to the world.
fn spawn_enemies(
    mut commands: Commands,
    mut entity_q: Query<(&Transform, &EntityInstance), Added<EntityInstance>>,
    asset_server: Res<AssetServer>,
) {
    for (transform, instance) in entity_q.iter_mut() {
        let id: &str = &instance.identifier;
        match id {
            "Bandit" => enemies::bandit::spawn_bandit(&mut commands, &asset_server, *transform),
            "BanditBuffed" => {
                enemies::bandit::spawn_buff_bandit(&mut commands, &asset_server, *transform);
            }
            "Crusader" => {
                enemies::crusader::spawn_crusader(&mut commands, &asset_server, *transform);
            }
            "L1Aimer" => enemies::aimers::spawn_aimer1(&mut commands, &asset_server, *transform),
            "L2Aimer" => enemies::aimers::spawn_aimer2(&mut commands, &asset_server, *transform),
            "L1Dasher" => enemies::dashers::spawn_dasher1(&mut commands, &asset_server, *transform),
            "L2Dasher" => enemies::dashers::spawn_dasher2(&mut commands, &asset_server, *transform),
            "L1Predictor" => {
                enemies::predictors::spawn_predictor1(&mut commands, &asset_server, *transform);
            }
            "L2Predictor" => {
                enemies::predictors::spawn_predictor2(&mut commands, &asset_server, *transform);
            }
            _ => continue,
        }
    }
}

/// Creates a function that despawns a set of wall entities when all trigger entities are gone.
macro_rules! create_wall_remover {
    ($name:tt, $trigger:ty, $remove:ty) => {
        fn $name(
            mut commands: Commands,
            remove_q: Query<Entity, With<$remove>>,
            trigger_q: Query<&$trigger>,
        ) {
            if trigger_q.is_empty() && !remove_q.is_empty() {
                for entity in remove_q.iter() {
                    commands.entity(entity).despawn();
                }
            }
        }
    };
}

create_wall_remover!(switch1_remover, Switch1, Switch1Wall);
create_wall_remover!(boss1_remover, Boss1ID, BossDefeatWall1);
create_wall_remover!(switch2_remover, Switch2, Switch2Wall);
create_wall_remover!(boss2_remover, Boss2ID, BossDefeatWall2);
create_wall_remover!(boss3_remover, Boss3ID, BossDefeatWall3);
create_wall_remover!(boss4_remover, Boss4ID, BossDefeatWall4);

#[derive(Resource)]
struct WallsCreated(pub [bool; 4]);

/// Creates a function that spawns wall entities when the player reaches a given height.
macro_rules! create_wall_creator {
    ($name:tt, $create:ty, $height_trigger:expr, $n:expr, $sprite:tt) => {
        fn $name(
            mut commands: Commands,
            create_q: Query<(Entity, &Transform), With<$create>>,
            mut walls: ResMut<WallsCreated>,
            player_pos: Res<PlayerPos>,
            asset_server: Res<AssetServer>,
        ) {
            if player_pos.0.y > $height_trigger && !walls.0[$n] {
                walls.0[$n] = true;
                for (entity, transform) in create_q.iter() {
                    let mut new_trans = *transform;
                    new_trans.translation.x += HALF_TILE_SIZE;
                    new_trans.translation.y += HALF_TILE_SIZE;

                    commands.spawn((
                        Sprite::from_image(asset_server.load($sprite)),
                        new_trans,
                    ));

                    commands.spawn((Collide { size: TILE_SIZE }, new_trans));

                    commands.entity(entity).despawn();
                }
            }
        }
    };
}

create_wall_creator!(boss1_creator, BossEnterWall1, 7860.0,  0, "wall_tiles/walltile1.png");
create_wall_creator!(boss2_creator, BossEnterWall2, 14210.0, 1, "wall_tiles/walltile2.png");
create_wall_creator!(boss3_creator, BossEnterWall3, 17310.0, 2, "wall_tiles/walltile3.png");
create_wall_creator!(boss4_creator, BossEnterWall4, 20320.0, 3, "wall_tiles/walltile4.png");
