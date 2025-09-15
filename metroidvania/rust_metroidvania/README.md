# Metroidvania Game Sample - Bevy Engine

A simple metroidvania-style game built with Rust and the Bevy game engine, featuring room-based exploration, ability progression, and enemy AI.

## Features

### Core Mechanics
- **Player Movement**: Arrow keys or WASD for movement, Space for jumping
- **Room-Based Level System**: Modular room architecture with graph-based connections
- **Ability System**: Unlockable abilities including double jump, dash, and wall jump
- **Enemy AI**: Multiple enemy types with patrol and chase behaviors
- **Physics**: Integrated with Rapier2D for realistic physics simulation

### Game Architecture
- **ECS Design**: Built on Bevy's Entity Component System
- **Modular Plugin System**: Organized into separate plugins for player, rooms, abilities, enemies, and physics
- **State Management**: Game states for main menu, in-game, and pause

### Enemy Types
1. **Drone**: Flying enemy that chases the player
2. **Spider**: Ground-based crawler with patrol patterns
3. **Turret**: Stationary enemy that detects players
4. **PatrolBot**: Ground-based patrol enemy

### Ability Progression
- **Double Jump**: Press Space twice to perform a double jump
- **Dash**: Press Shift + direction for a quick dash
- **Wall Jump**: Jump off walls when touching them

## Controls

- **Movement**: Arrow Keys or A/D
- **Jump**: Space or Up Arrow
- **Dash**: Left Shift + Direction
- **Pause**: Escape
- **Start Game**: Enter (from main menu)

## Project Structure

```
rust_metroidvania/
├── src/
│   ├── main.rs          # Main game loop and state management
│   ├── player.rs        # Player controller and animation
│   ├── room.rs          # Room system and level generation
│   ├── abilities.rs     # Ability system and upgrades
│   ├── enemies.rs       # Enemy AI and behaviors
│   └── physics.rs       # Physics and collision handling
├── assets/
│   └── sprites/         # Generated sprite assets
└── Cargo.toml           # Dependencies and configuration
```

## Running the Game

```bash
# Build the project
cargo build --release

# Run the game
cargo run --release
```

## Development

The game uses Bevy 0.15 with the following key dependencies:
- **bevy**: Core game engine
- **bevy_rapier2d**: 2D physics engine integration

### Adding New Abilities

To add a new ability:
1. Add it to the `Ability` enum in `room.rs`
2. Add a flag in `PlayerAbilities` struct in `abilities.rs`
3. Implement the ability handler function
4. Connect it to the update systems

### Creating New Rooms

Rooms are defined using a 2D tile array in the `RoomData` structure. Each room can have:
- Solid walls
- Platforms
- Save points
- Enemy spawn locations
- Transition points with ability gates

## Generated Assets

The project includes AI-generated pixel art sprites for:
- Player character sprite sheet with animations
- Enemy sprites for different types
- Tileset for environment and platforms

## Future Enhancements

- [ ] Boss battles with unique mechanics
- [ ] More diverse room layouts
- [ ] Upgrade system for abilities
- [ ] Map system for navigation
- [ ] Sound effects and music
- [ ] Particle effects for abilities
- [ ] Health and damage system
- [ ] Collectibles and power-ups