use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (
                player_movement,
                player_jump,
                animate_player_sprite,
            ));
    }
}

#[derive(Component)]
pub struct Player {
    pub speed: f32,
    pub jump_strength: f32,
    pub is_grounded: bool,
}

#[derive(Component)]
struct AnimationIndices {
    first: usize,
    last: usize,
}

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture = asset_server.load("sprites/player_sprite_sheet_2025-09-15T08-38-39-324Z_1.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(32, 32), 7, 1, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    let animation_indices = AnimationIndices { first: 0, last: 3 };

    commands.spawn((
        Player {
            speed: 200.0,
            jump_strength: 400.0,
            is_grounded: false,
        },
        Sprite {
            image: texture.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: texture_atlas_layout,
                index: animation_indices.first,
            }),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 10.0),
        animation_indices,
        AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
        RigidBody::Dynamic,
        Collider::cuboid(16.0, 16.0),
        Velocity::default(),
        GravityScale(2.0),
        LockedAxes::ROTATION_LOCKED,
    ));
}

fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Velocity, With<Player>>,
    player_query: Query<&Player>,
) {
    let Ok(mut velocity) = query.get_single_mut() else { return };
    let Ok(player) = player_query.get_single() else { return };

    let mut move_delta = 0.0;

    if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
        move_delta -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD) {
        move_delta += 1.0;
    }

    velocity.linvel.x = move_delta * player.speed;
}

fn player_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Velocity, &Player)>,
) {
    let Ok((mut velocity, player)) = query.get_single_mut() else { return };

    if (keyboard_input.just_pressed(KeyCode::Space) || keyboard_input.just_pressed(KeyCode::ArrowUp))
        && player.is_grounded
    {
        velocity.linvel.y = player.jump_strength;
    }
}

fn animate_player_sprite(
    time: Res<Time>,
    mut query: Query<(&AnimationIndices, &mut AnimationTimer, &mut Sprite, &Velocity), With<Player>>,
) {
    for (indices, mut timer, mut sprite, velocity) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished() && velocity.linvel.x.abs() > 0.1 {
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = if atlas.index >= indices.last {
                    indices.first
                } else {
                    atlas.index + 1
                };
            }
        }

        if velocity.linvel.x < -0.1 {
            sprite.flip_x = true;
        } else if velocity.linvel.x > 0.1 {
            sprite.flip_x = false;
        }
    }
}