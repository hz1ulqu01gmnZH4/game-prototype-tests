use bevy::prelude::*;

pub struct AbilityPlugin;

impl Plugin for AbilityPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<PlayerAbilities>()
            .add_systems(Update, (
                handle_double_jump,
                handle_dash,
                handle_wall_jump,
            ));
    }
}

#[derive(Resource, Default)]
pub struct PlayerAbilities {
    pub has_double_jump: bool,
    pub has_dash: bool,
    pub has_wall_jump: bool,
    pub double_jump_used: bool,
    pub dash_cooldown: Timer,
    pub is_dashing: bool,
}

impl PlayerAbilities {
    pub fn new() -> Self {
        Self {
            has_double_jump: false,
            has_dash: false,
            has_wall_jump: false,
            double_jump_used: false,
            dash_cooldown: Timer::from_seconds(0.5, TimerMode::Once),
            is_dashing: false,
        }
    }

    pub fn unlock_double_jump(&mut self) {
        self.has_double_jump = true;
    }

    pub fn unlock_dash(&mut self) {
        self.has_dash = true;
    }

    pub fn unlock_wall_jump(&mut self) {
        self.has_wall_jump = true;
    }
}

fn handle_double_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut abilities: ResMut<PlayerAbilities>,
    mut player_query: Query<&mut bevy_rapier2d::prelude::Velocity, With<crate::player::Player>>,
) {
    if !abilities.has_double_jump {
        return;
    }

    let Ok(mut velocity) = player_query.get_single_mut() else { return };

    if keyboard_input.just_pressed(KeyCode::Space) && !abilities.double_jump_used {
        velocity.linvel.y = 350.0;
        abilities.double_jump_used = true;
    }
}

fn handle_dash(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut abilities: ResMut<PlayerAbilities>,
    mut player_query: Query<&mut bevy_rapier2d::prelude::Velocity, With<crate::player::Player>>,
) {
    if !abilities.has_dash {
        return;
    }

    abilities.dash_cooldown.tick(time.delta());

    let Ok(mut velocity) = player_query.get_single_mut() else { return };

    if keyboard_input.just_pressed(KeyCode::ShiftLeft) && abilities.dash_cooldown.finished() {
        let dash_direction = if keyboard_input.pressed(KeyCode::ArrowLeft) {
            -1.0
        } else if keyboard_input.pressed(KeyCode::ArrowRight) {
            1.0
        } else {
            0.0
        };

        if dash_direction != 0.0 {
            velocity.linvel.x = dash_direction * 500.0;
            abilities.is_dashing = true;
            abilities.dash_cooldown.reset();
        }
    }

    if abilities.is_dashing && abilities.dash_cooldown.elapsed_secs() > 0.2 {
        abilities.is_dashing = false;
    }
}

fn handle_wall_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    abilities: Res<PlayerAbilities>,
    mut player_query: Query<(&mut bevy_rapier2d::prelude::Velocity, &Transform), With<crate::player::Player>>,
) {
    if !abilities.has_wall_jump {
        return;
    }

    let Ok((mut velocity, _transform)) = player_query.get_single_mut() else { return };

    if keyboard_input.just_pressed(KeyCode::Space) {
        velocity.linvel.y = 300.0;
        velocity.linvel.x = if keyboard_input.pressed(KeyCode::ArrowLeft) {
            200.0
        } else if keyboard_input.pressed(KeyCode::ArrowRight) {
            -200.0
        } else {
            0.0
        };
    }
}