use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use std::collections::HashMap;

pub struct RoomPlugin;

impl Plugin for RoomPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<CurrentRoom>()
            .init_resource::<RoomGraph>()
            .add_systems(Startup, setup_initial_room)
            .add_systems(Update, check_room_transitions);
    }
}

#[derive(Component)]
pub struct Room {
    pub id: RoomId,
    pub width: f32,
    pub height: f32,
}

#[derive(Component)]
pub struct RoomTransition {
    pub from: RoomId,
    pub to: RoomId,
    pub required_ability: Option<Ability>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RoomId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ability {
    DoubleJump,
    Dash,
    WallJump,
}

#[derive(Resource, Default)]
pub struct CurrentRoom {
    pub room_id: RoomId,
}

#[derive(Resource, Default)]
pub struct RoomGraph {
    pub rooms: HashMap<RoomId, RoomData>,
    pub connections: Vec<RoomConnection>,
}

pub struct RoomData {
    pub position: Vec2,
    pub size: Vec2,
    pub tile_data: Vec<Vec<TileType>>,
}

pub struct RoomConnection {
    pub from: RoomId,
    pub to: RoomId,
    pub required_ability: Option<Ability>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TileType {
    Empty,
    Solid,
    Platform,
    Spike,
    SavePoint,
}

fn setup_initial_room(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut room_graph: ResMut<RoomGraph>,
) {
    let tileset_texture = asset_server.load("sprites/tileset_2025-09-15T08-39-01-975Z_1.png");

    let starting_room = RoomData {
        position: Vec2::ZERO,
        size: Vec2::new(20.0 * 16.0, 15.0 * 16.0),
        tile_data: generate_basic_room(),
    };

    room_graph.rooms.insert(RoomId(0), starting_room);

    spawn_room_tiles(&mut commands, &room_graph.rooms[&RoomId(0)], tileset_texture);

    spawn_room_boundaries(&mut commands, &room_graph.rooms[&RoomId(0)]);
}

fn generate_basic_room() -> Vec<Vec<TileType>> {
    let width = 20;
    let height = 15;
    let mut tiles = vec![vec![TileType::Empty; width]; height];

    for x in 0..width {
        tiles[0][x] = TileType::Solid;
        tiles[height - 1][x] = TileType::Solid;
    }

    for y in 0..height {
        tiles[y][0] = TileType::Solid;
        tiles[y][width - 1] = TileType::Solid;
    }

    for x in 5..10 {
        tiles[10][x] = TileType::Platform;
    }
    for x in 12..17 {
        tiles[7][x] = TileType::Platform;
    }

    tiles[height - 2][width / 2] = TileType::SavePoint;

    tiles
}

fn spawn_room_tiles(commands: &mut Commands, room_data: &RoomData, texture: Handle<Image>) {
    let tile_size = 16.0;

    for (y, row) in room_data.tile_data.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let position = Vec2::new(
                x as f32 * tile_size - room_data.size.x / 2.0,
                room_data.size.y / 2.0 - y as f32 * tile_size,
            );

            match tile {
                TileType::Solid => {
                    commands.spawn((
                        Sprite::from_color(Color::srgb(0.3, 0.3, 0.4), Vec2::splat(tile_size)),
                        Transform::from_xyz(position.x, position.y, 0.0),
                        Collider::cuboid(tile_size / 2.0, tile_size / 2.0),
                        RigidBody::Fixed,
                    ));
                }
                TileType::Platform => {
                    commands.spawn((
                        Sprite::from_color(Color::srgb(0.5, 0.5, 0.6), Vec2::new(tile_size, tile_size / 2.0)),
                        Transform::from_xyz(position.x, position.y + tile_size / 4.0, 0.0),
                        Collider::cuboid(tile_size / 2.0, tile_size / 4.0),
                        RigidBody::Fixed,
                    ));
                }
                TileType::SavePoint => {
                    commands.spawn((
                        Sprite::from_color(Color::srgb(0.2, 0.8, 0.2), Vec2::splat(tile_size)),
                        Transform::from_xyz(position.x, position.y, 1.0),
                    ));
                }
                _ => {}
            }
        }
    }
}

fn spawn_room_boundaries(commands: &mut Commands, room_data: &RoomData) {
    let thickness = 10.0;

    commands.spawn((
        Transform::from_xyz(0.0, -room_data.size.y / 2.0 - thickness / 2.0, 0.0),
        Collider::cuboid(room_data.size.x / 2.0 + thickness, thickness / 2.0),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Transform::from_xyz(0.0, room_data.size.y / 2.0 + thickness / 2.0, 0.0),
        Collider::cuboid(room_data.size.x / 2.0 + thickness, thickness / 2.0),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Transform::from_xyz(-room_data.size.x / 2.0 - thickness / 2.0, 0.0, 0.0),
        Collider::cuboid(thickness / 2.0, room_data.size.y / 2.0 + thickness),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Transform::from_xyz(room_data.size.x / 2.0 + thickness / 2.0, 0.0, 0.0),
        Collider::cuboid(thickness / 2.0, room_data.size.y / 2.0 + thickness),
        RigidBody::Fixed,
    ));
}

fn check_room_transitions() {
}