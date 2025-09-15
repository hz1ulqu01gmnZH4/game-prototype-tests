use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

mod player;
mod room;
mod abilities;
mod enemies;
mod physics;

use player::PlayerPlugin;
use room::RoomPlugin;
use abilities::AbilityPlugin;
use enemies::EnemyPlugin;
use physics::PhysicsPlugin as GamePhysicsPlugin;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
enum GameState {
    #[default]
    MainMenu,
    InGame,
    Paused,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0))
        .add_plugins(RapierDebugRenderPlugin::default())
        .init_state::<GameState>()
        .add_plugins((
            PlayerPlugin,
            RoomPlugin,
            AbilityPlugin,
            EnemyPlugin,
            GamePhysicsPlugin,
        ))
        .add_systems(Startup, setup_camera)
        .add_systems(Update, game_state_input_system)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn game_state_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameState::MainMenu => {},
            GameState::InGame => next_state.set(GameState::Paused),
            GameState::Paused => next_state.set(GameState::InGame),
        }
    }

    if keyboard_input.just_pressed(KeyCode::Enter) && *state.get() == GameState::MainMenu {
        next_state.set(GameState::InGame);
    }
}