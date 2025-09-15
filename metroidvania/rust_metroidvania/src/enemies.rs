use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_enemies)
            .add_systems(Update, (
                enemy_patrol_movement,
                enemy_chase_player,
                animate_enemy_sprites,
            ));
    }
}

#[derive(Component)]
pub struct Enemy {
    pub health: i32,
    pub damage: i32,
    pub speed: f32,
    pub detection_range: f32,
    pub enemy_type: EnemyType,
}

#[derive(Component, Clone, Copy)]
pub enum EnemyType {
    Drone,
    Spider,
    Turret,
    PatrolBot,
}

#[derive(Component)]
struct PatrolPath {
    start: Vec2,
    end: Vec2,
    current_target: Vec2,
}

fn spawn_enemies(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let enemy_texture: Handle<Image> = asset_server.load("sprites/enemy_sprites_2025-09-15T08-39-22-128Z_1.png");

    commands.spawn((
        Enemy {
            health: 3,
            damage: 1,
            speed: 50.0,
            detection_range: 150.0,
            enemy_type: EnemyType::Drone,
        },
        Sprite::from_color(Color::srgb(0.8, 0.2, 0.2), Vec2::splat(24.0)),
        Transform::from_xyz(100.0, 50.0, 5.0),
        RigidBody::KinematicVelocityBased,
        Collider::ball(12.0),
        Velocity::default(),
        PatrolPath {
            start: Vec2::new(100.0, 50.0),
            end: Vec2::new(200.0, 50.0),
            current_target: Vec2::new(200.0, 50.0),
        },
    ));

    commands.spawn((
        Enemy {
            health: 2,
            damage: 1,
            speed: 30.0,
            detection_range: 100.0,
            enemy_type: EnemyType::Spider,
        },
        Sprite::from_color(Color::srgb(0.6, 0.2, 0.2), Vec2::splat(20.0)),
        Transform::from_xyz(-50.0, -80.0, 5.0),
        RigidBody::Dynamic,
        Collider::cuboid(10.0, 8.0),
        Velocity::default(),
        GravityScale(1.0),
        PatrolPath {
            start: Vec2::new(-100.0, -80.0),
            end: Vec2::new(0.0, -80.0),
            current_target: Vec2::new(0.0, -80.0),
        },
    ));

    commands.spawn((
        Enemy {
            health: 5,
            damage: 2,
            speed: 0.0,
            detection_range: 200.0,
            enemy_type: EnemyType::Turret,
        },
        Sprite::from_color(Color::srgb(0.7, 0.3, 0.1), Vec2::splat(28.0)),
        Transform::from_xyz(0.0, 100.0, 5.0),
        RigidBody::Fixed,
        Collider::cuboid(14.0, 14.0),
    ));
}

fn enemy_patrol_movement(
    mut enemies: Query<(&mut Velocity, &mut PatrolPath, &Transform, &Enemy), Without<crate::player::Player>>,
) {
    for (mut velocity, mut patrol, transform, enemy) in enemies.iter_mut() {
        if matches!(enemy.enemy_type, EnemyType::Turret) {
            continue;
        }

        let current_pos = transform.translation.truncate();
        let distance_to_target = current_pos.distance(patrol.current_target);

        if distance_to_target < 5.0 {
            patrol.current_target = if patrol.current_target == patrol.end {
                patrol.start
            } else {
                patrol.end
            };
        }

        let direction = (patrol.current_target - current_pos).normalize();

        match enemy.enemy_type {
            EnemyType::Drone => {
                velocity.linvel = direction * enemy.speed;
            }
            EnemyType::Spider | EnemyType::PatrolBot => {
                velocity.linvel.x = direction.x * enemy.speed;
            }
            _ => {}
        }
    }
}

fn enemy_chase_player(
    player_query: Query<&Transform, With<crate::player::Player>>,
    mut enemies: Query<(&mut Velocity, &Transform, &Enemy), Without<crate::player::Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else { return };
    let player_pos = player_transform.translation.truncate();

    for (mut velocity, enemy_transform, enemy) in enemies.iter_mut() {
        let enemy_pos = enemy_transform.translation.truncate();
        let distance = enemy_pos.distance(player_pos);

        if distance < enemy.detection_range {
            let direction = (player_pos - enemy_pos).normalize();

            match enemy.enemy_type {
                EnemyType::Drone => {
                    velocity.linvel = direction * enemy.speed * 1.5;
                }
                EnemyType::Spider | EnemyType::PatrolBot => {
                    velocity.linvel.x = direction.x * enemy.speed * 1.5;
                }
                EnemyType::Turret => {
                }
            }
        }
    }
}

fn animate_enemy_sprites(
    mut enemies: Query<(&mut Sprite, &Velocity, &Enemy)>,
) {
    for (mut sprite, velocity, enemy) in enemies.iter_mut() {
        match enemy.enemy_type {
            EnemyType::Drone => {
                sprite.color = Color::srgb(
                    0.8 + (velocity.linvel.length() / 100.0).min(0.2),
                    0.2,
                    0.2,
                );
            }
            EnemyType::Spider | EnemyType::PatrolBot => {
                if velocity.linvel.x < -0.1 {
                    sprite.flip_x = true;
                } else if velocity.linvel.x > 0.1 {
                    sprite.flip_x = false;
                }
            }
            _ => {}
        }
    }
}