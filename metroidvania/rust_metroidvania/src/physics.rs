use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            check_grounded,
            handle_collisions,
        ));
    }
}

fn check_grounded(
    mut player_query: Query<(&mut crate::player::Player, &Transform)>,
    rapier_context: ReadDefaultRapierContext,
) {
    for (mut player, transform) in player_query.iter_mut() {
        let ray_pos = transform.translation.truncate();
        let ray_dir = Vec2::new(0.0, -1.0);
        let max_distance = 20.0;
        let solid = true;

        if let Some(_hit) = rapier_context.cast_ray(
            ray_pos,
            ray_dir,
            max_distance,
            solid,
            QueryFilter::default(),
        ) {
            player.is_grounded = true;
        } else {
            player.is_grounded = false;
        }
    }
}

fn handle_collisions(
    rapier_context: ReadDefaultRapierContext,
    player_query: Query<Entity, With<crate::player::Player>>,
    enemy_query: Query<Entity, With<crate::enemies::Enemy>>,
    mut player_health: Local<i32>,
    mut damage_cooldown: Local<Timer>,
    time: Res<Time>,
) {
    if *player_health == 0 {
        *player_health = 10;
    }

    damage_cooldown.tick(time.delta());
    if damage_cooldown.paused() {
        damage_cooldown.unpause();
    }
    if damage_cooldown.finished() {
        damage_cooldown.set_duration(std::time::Duration::from_secs(1));
        damage_cooldown.reset();
        damage_cooldown.pause();
    }

    let Ok(player_entity) = player_query.get_single() else { return };

    for enemy_entity in enemy_query.iter() {
        if rapier_context.intersection_pair(player_entity, enemy_entity).is_some() {
            if damage_cooldown.paused() {
                *player_health = (*player_health - 1).max(0);
                damage_cooldown.unpause();

                if *player_health <= 0 {
                    info!("Player defeated!");
                } else {
                    info!("Player hit! Health: {}", *player_health);
                }
            }
        }
    }
}