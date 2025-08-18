# Breakout Game Architecture Documentation

## Table of Contents
1. [Overview](#overview)
2. [Technology Stack](#technology-stack)
3. [Architecture Pattern](#architecture-pattern)
4. [Project Structure](#project-structure)
5. [Core Systems](#core-systems)
6. [Game Flow](#game-flow)
7. [Entity Component System](#entity-component-system)
8. [Physics and Collision](#physics-and-collision)
9. [Rendering Pipeline](#rendering-pipeline)
10. [Audio System](#audio-system)
11. [Power-up System](#power-up-system)
12. [Level Design](#level-design)
13. [Performance Considerations](#performance-considerations)
14. [Development Guidelines](#development-guidelines)

## Overview

Breakout is a modern implementation of the classic arcade game built using Rust and the Bevy game engine. The architecture leverages Entity Component System (ECS) patterns for clean separation of concerns, high performance, and maintainability.

### Key Design Principles
- **Data-Oriented Design**: Using ECS for cache-friendly data layouts
- **Composition over Inheritance**: Entities are composed of components
- **System Modularity**: Each system handles a specific aspect of gameplay
- **Resource Management**: Centralized asset and state management
- **Frame-Independent Physics**: Consistent gameplay across different frame rates

## Technology Stack

- **Language**: Rust (Edition 2021)
- **Game Engine**: Bevy 0.14
- **ECS Framework**: Bevy ECS (built-in)
- **Random Generation**: rand 0.8
- **Build System**: Cargo
- **Platform Support**: Windows, macOS, Linux

## Architecture Pattern

The game uses the Entity Component System (ECS) pattern, which separates:

- **Entities**: Unique identifiers for game objects
- **Components**: Data containers attached to entities
- **Systems**: Logic that operates on entities with specific components
- **Resources**: Global shared state

```
┌─────────────────────────────────────────────┐
│                  App Runner                  │
├─────────────────────────────────────────────┤
│                Bevy Engine                   │
├──────────────┬──────────────┬───────────────┤
│   Systems    │  Components  │   Resources   │
├──────────────┼──────────────┼───────────────┤
│ • Movement   │ • Ball       │ • GameState   │
│ • Collision  │ • Paddle     │ • GameTextures│
│ • Input      │ • Brick      │ • GameAudio   │
│ • Rendering  │ • Powerup    │ • Settings    │
│ • Audio      │ • Collider   │               │
│ • UI         │ • Transform  │               │
└──────────────┴──────────────┴───────────────┘
```

## Project Structure

### Source Files (`src/`)

#### Core Module Files

- **`main.rs`** (src/main.rs:1-276)
  - Application entry point and plugin configuration
  - State machine setup for game flow
  - System scheduling and ordering
  - Input handling for menus and game state transitions

- **`lib.rs`** (src/lib.rs)
  - Module exports and public API
  - Re-exports commonly used types

#### Component Definitions

- **`components.rs`** (src/components.rs:1-230)
  - All ECS component definitions
  - Game entities: Ball, Paddle, Brick
  - UI markers: ScoreboardUi, MenuUi, GameOverUi
  - Powerup components and effects
  - Collision and physics components

#### System Implementations

- **`systems.rs`** (src/systems.rs:1-500+)
  - Core gameplay systems
  - Movement systems: paddle, ball, powerups
  - Collision detection and response
  - Game state management
  - UI update systems

- **`setup.rs`** (src/setup.rs)
  - Level initialization and brick spawning
  - UI setup for different game states
  - Entity spawning logic
  - Asset loading coordination

#### Feature Modules

- **`powerups.rs`** (src/powerups.rs:1-400+)
  - Powerup spawning system (30% drop chance)
  - Collection detection
  - Effect application systems
  - Duration management
  - Visual feedback systems

- **`audio.rs`** (src/audio.rs:1-200+)
  - Audio asset loading
  - Music management based on game state
  - Sound effect triggering
  - Volume control

- **`assets.rs`** (src/assets.rs)
  - Texture loading and management
  - Sprite atlas handling
  - Asset path definitions

#### Development Tools

- **`dev_console.rs`** (src/dev_console.rs) [Debug builds only]
  - Real-time performance monitoring
  - Entity count tracking
  - Debug command processing
  - Cheat codes (invincibility)

- **`profiling.rs`** (src/profiling.rs) [Debug builds only]
  - Frame time analysis
  - Performance warnings
  - System timing metrics

## Core Systems

### 1. Input System
Handles player input for paddle movement and game controls.

**File**: src/systems.rs:19-48
```rust
pub fn paddle_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &Collider), With<Paddle>>,
    time: Res<Time>,
    window: Query<&Window>,
)
```

**Responsibilities**:
- Keyboard input processing (Arrow keys, A/D)
- Mouse input for paddle control
- Boundary clamping to keep paddle on screen

### 2. Physics System
Manages ball movement and velocity updates.

**File**: src/systems.rs:94-106
```rust
pub fn ball_movement_system(
    mut ball_query: Query<(&Ball, &mut Transform)>,
    time: Res<Time>,
    game_state: Res<GameState>,
)
```

**Features**:
- Frame-independent movement using delta time
- Velocity-based movement
- Speed modifiers from powerups

### 3. Collision System
Detects and resolves collisions between game entities.

**Files**: 
- src/systems.rs:108-180 (Wall collisions)
- src/systems.rs:182-230 (Paddle collisions)
- src/systems.rs:232-350 (Brick collisions)

**Collision Types**:
- **Ball-Wall**: Velocity reflection
- **Ball-Paddle**: Angle-based deflection
- **Ball-Brick**: Damage application and scoring

**Collision Algorithm**:
```
1. Calculate AABB overlap
2. Determine collision normal
3. Apply velocity reflection: v' = v - 2(v·n)n
4. Add angle variation for paddle hits
```

### 4. Game State Management
Tracks game progression and handles state transitions.

**File**: src/systems.rs:400-450
```rust
pub fn check_game_status_system(
    mut game_state: ResMut<GameState>,
    brick_query: Query<&Brick>,
    mut next_state: ResMut<NextState<GameStatus>>,
)
```

**State Machine**:
```
Menu ──┬──> Playing ──> Paused
       │       │           │
       │       ├──> GameOver
       │       └──> Victory
       └────────────────┘
```

### 5. UI System
Updates and renders game UI elements.

**File**: src/systems.rs:452-500
```rust
pub fn update_ui_system(
    game_state: Res<GameState>,
    mut query: Query<&mut Text, With<ScoreboardUi>>,
)
```

**UI Elements**:
- Score display
- Lives indicator (hearts)
- Level counter
- Active powerup indicators
- FPS counter (debug mode)

## Game Flow

### Initialization Sequence
1. **Asset Loading** (src/assets.rs, src/audio.rs)
   - Load textures for sprites
   - Load audio files (OGG format)
   - Initialize resource handles

2. **System Registration** (src/main.rs:25-131)
   - Register update systems
   - Set up state transitions
   - Configure render pipeline

3. **Level Setup** (src/setup.rs)
   - Spawn paddle at bottom center
   - Create ball attached to paddle
   - Generate brick layout for current level
   - Initialize UI elements

### Game Loop
```
┌─────────────┐
│  Start Menu │
└──────┬──────┘
       │ Space
┌──────▼──────┐
│   Playing   │◄─────┐
└──────┬──────┘      │
   P │ │ Lives=0     │ R (Restart)
┌────▼─▼──────┐      │
│   Paused    │      │
└──────┬──────┘      │
     P │             │
       └─────────────┘
```

### Frame Update Sequence
1. **Input Processing** - Read keyboard/mouse state
2. **Movement Updates** - Apply velocity to entities
3. **Collision Detection** - Check all collision pairs
4. **Collision Resolution** - Update velocities and health
5. **State Updates** - Score, lives, level progression
6. **PowerUp Processing** - Spawn, move, collect, apply effects
7. **Audio Triggers** - Play sounds for game events
8. **UI Updates** - Refresh displayed values
9. **Rendering** - Draw all visible entities

## Entity Component System

### Core Entities

#### Ball Entity
**Components**:
- `Ball` - Velocity, speed, radius (src/components.rs:15-26)
- `Transform` - Position and rotation
- `Sprite` - Visual representation
- `FireBall` (optional) - Fire powerup state

**Behavior**:
- Bounces off walls, paddle, and bricks
- Destroys bricks on collision
- Can have special effects (fire, speed boost)

#### Paddle Entity
**Components**:
- `Paddle` - Marker component (src/components.rs:31)
- `Transform` - Position
- `Sprite` - Visual representation
- `Collider` - Collision bounds

**Behavior**:
- Controlled by player input
- Bounces ball with angle variation
- Can be widened by powerup

#### Brick Entity
**Components**:
- `Brick` - Health, points (src/components.rs:38-42)
- `Transform` - Position
- `Sprite` - Visual representation
- `Collider` - Collision bounds
- `FrozenBrick` (optional) - Frost effect marker

**Behavior**:
- Takes damage from ball hits
- Changes color based on health
- Drops powerups when destroyed (30% chance)

### Component Composition Examples

```rust
// Ball entity composition
commands.spawn((
    Ball::default(),
    SpriteBundle { ... },
    // Optional components
    FireBall { hit_bricks: vec![] },
));

// Brick entity composition
commands.spawn((
    Brick { health: 3, points: 30 },
    SpriteBundle { ... },
    Collider { size: BRICK_SIZE },
    // Optional based on powerup
    FrozenBrick,
));
```

## Physics and Collision

### Physics Constants
**File**: src/systems.rs:8-17
```rust
pub const PADDLE_SPEED: f32 = 500.0;  // Pixels per second
pub const BALL_SPEED: f32 = 400.0;    // Base ball speed
pub const BALL_SIZE: f32 = 16.0;      // Ball diameter
pub const PADDLE_SIZE: Vec2 = Vec2::new(120.0, 20.0);
pub const BRICK_SIZE: Vec2 = Vec2::new(80.0, 30.0);
```

### Collision Detection

#### AABB (Axis-Aligned Bounding Box)
Used for rectangular entities (paddle, bricks):
```rust
// Check if ball overlaps with rectangle
let closest_x = ball_pos.x.clamp(rect_pos.x - half_size.x, rect_pos.x + half_size.x);
let closest_y = ball_pos.y.clamp(rect_pos.y - half_size.y, rect_pos.y + half_size.y);
let distance = Vec2::new(ball_pos.x - closest_x, ball_pos.y - closest_y).length();
if distance < ball_radius { /* Collision detected */ }
```

#### Circle-Circle Collision
Used for ball-ball interactions (multi-ball powerup):
```rust
let distance = (ball1_pos - ball2_pos).length();
if distance < ball1_radius + ball2_radius { /* Collision */ }
```

### Bounce Mechanics

#### Wall Bounce
Simple velocity reflection:
```rust
// Vertical wall
ball.velocity.x = -ball.velocity.x;
// Horizontal wall
ball.velocity.y = -ball.velocity.y;
```

#### Paddle Bounce
Angle varies based on hit position:
```rust
let hit_position = (ball_x - paddle_x) / (paddle_width / 2.0);
let angle = hit_position * std::f32::consts::PI / 3.0; // ±60 degrees
ball.velocity = Vec2::new(angle.sin(), angle.cos()) * ball.speed;
```

## Rendering Pipeline

### Sprite Management
- **Textures**: Loaded from `assets/sprites/` directory
- **Sprite Sizes**: Defined in component custom_size fields
- **Z-Ordering**:
  - Background: 0
  - Bricks: 1
  - Ball: 2
  - Powerups: 2
  - Paddle: 3
  - UI: 10

### Visual Effects
- **Brick Damage**: Color tinting based on health
- **Frozen Bricks**: Blue tint (Color::srgb(0.5, 0.8, 1.0))
- **Fire Ball**: Orange/red sprite variant
- **Powerup Indicators**: Icons displayed in UI

## Audio System

### Audio Architecture
**File**: src/audio.rs

#### Components
- `GameAudio` resource - Handles to all audio assets
- `BackgroundMusic` component - Marks music entities
- `SoundEffect` component - Marks sound effect entities
- `AudioSettings` resource - Volume and enable flags

#### Music Tracks
- **Menu Theme**: Plays on main menu
- **Game Theme**: Plays during gameplay
- **Victory Theme**: Plays on victory screen

#### Sound Effects
- Ball hits (paddle, wall, brick)
- Brick destruction
- Powerup collection
- Life lost
- Game over
- Victory fanfare

### Audio Format Requirements
- **Format**: OGG Vorbis
- **Sample Rate**: 44100 Hz
- **Quality**: 5 (balanced)
- **Location**: `assets/audio/`

## Power-up System

### Power-up Types
**File**: src/components.rs:183-196

1. **FireCoin** - Ball passes through bricks
2. **FrostCoin** - Freezes bricks (one-hit break)
3. **SpeedCoin** - 50% speed boost
4. **MultiBall** - Spawns additional ball
5. **WidePaddle** - 50% wider paddle (10 seconds)
6. **PaddleSpeed** - Double paddle speed (10 seconds)

### Drop Mechanics
**File**: src/powerups.rs:17-60
- **Drop Chance**: 30% when brick destroyed
- **Fall Speed**: 150 pixels/second
- **Collection**: On paddle contact

### Effect Implementation

#### Timed Effects
Managed by `ActivePowerup` component with duration countdown:
```rust
pub struct ActivePowerup {
    pub powerup_type: PowerupType,
    pub duration: f32,  // Seconds remaining
    pub stacks: u32,    // For cumulative effects
}
```

#### Instant Effects
Applied immediately on collection:
- MultiBall: Spawns new ball entity
- FireCoin: Adds `FireBall` component
- FrostCoin: Adds `FrozenBrick` to all bricks

## Level Design

### Level Progression
**Levels**: 1-5 with increasing difficulty

#### Level 1
- 6 rows × 10 columns
- Health: 1-3 (top to bottom)
- Basic brick layout

#### Level 2-5
- Increased brick health
- Different patterns
- More purple (6-health) bricks
- Faster ball speed multiplier

### Brick Layouts
**File**: src/setup.rs:spawn_bricks_for_level()

```rust
// Brick generation pattern
for row in 0..BRICK_ROWS {
    for column in 0..BRICK_COLUMNS {
        let health = calculate_health_for_position(row, level);
        let brick_type = BrickType::from_health(health);
        // Spawn brick entity
    }
}
```

### Scoring System
- Red brick (1 hit): 10 points
- Orange brick (2 hits): 20 points
- Yellow brick (3 hits): 30 points
- Green brick (4 hits): 40 points
- Blue brick (5 hits): 50 points
- Purple brick (6 hits): 60 points

## Performance Considerations

### Optimization Strategies

1. **ECS Cache Locality**
   - Components stored in dense arrays
   - Systems iterate over contiguous memory
   - Minimizes cache misses

2. **Query Filtering**
   - Use `With<>` and `Without<>` filters
   - Reduces iteration overhead
   - Example: `Query<&Transform, (With<Ball>, Without<Paddle>)>`

3. **Fixed Timestep Physics**
   - Consistent simulation regardless of frame rate
   - Prevents physics instability
   - Uses `Time::delta_seconds()` for movement

4. **Spatial Partitioning**
   - Bricks arranged in grid
   - Could implement quadtree for many entities
   - Currently not needed due to low entity count

5. **Asset Management**
   - Textures loaded once at startup
   - Audio files cached in memory
   - Sprite batching handled by Bevy

### Performance Metrics
**File**: src/profiling.rs (Debug builds)

- Target FPS: 60
- Warning threshold: <30 FPS
- Typical entity count: 50-100
- Memory usage: ~50-100 MB

## Development Guidelines

### Code Organization

1. **Module Structure**
   - One system per logical operation
   - Components in `components.rs`
   - Systems in `systems.rs` or feature modules
   - Resources defined near usage

2. **Naming Conventions**
   - Systems: `*_system` suffix
   - Components: PascalCase
   - Resources: PascalCase
   - Constants: SCREAMING_SNAKE_CASE

3. **Error Handling**
   - Use `Option` for optional resources
   - Log errors with appropriate levels
   - Graceful fallbacks for missing assets

### Testing Strategy

1. **Unit Tests**
   - Component creation
   - Physics calculations
   - Collision detection math

2. **Integration Tests**
   - System interactions
   - State transitions
   - Full game loop

3. **Manual Testing**
   - Playtest all powerups
   - Verify audio sync
   - Check all UI states

### Adding New Features

#### Adding a New Powerup
1. Define variant in `PowerupType` enum
2. Add texture to `GameTextures`
3. Implement collection logic in `powerup_collection_system`
4. Create effect system (e.g., `new_powerup_effect_system`)
5. Register system in main.rs
6. Add UI indicator if timed

#### Adding a New Brick Type
1. Add variant to `BrickType` enum
2. Create texture asset
3. Update `from_health()` mapping
4. Adjust spawn logic in `setup.rs`
5. Update scoring calculation

### Debug Features

#### Developer Console (F1)
**File**: src/dev_console.rs
- FPS display
- Entity counts
- Collision visualization
- Invincibility mode

#### Logging
**Configuration**: src/main.rs:28-35
```rust
.set(bevy::log::LogPlugin {
    level: bevy::log::Level::INFO,
    filter: "breakout=info,bevy_render=warn,bevy_ecs=warn,wgpu=error",
})
```

### Build Configurations

#### Debug Build
```bash
cargo build
```
- Includes dev console
- Performance profiling
- Debug symbols
- Optimizations disabled

#### Release Build
```bash
cargo build --release
```
- No debug features
- Full optimizations
- Stripped binary
- Smaller size

### Platform Considerations

#### Windows
- Icon set via winres in build.rs
- DirectX 12/11 or Vulkan rendering
- Native file dialogs

#### macOS
- Metal rendering backend
- Retina display support
- App bundle creation

#### Linux
- Vulkan/OpenGL rendering
- X11/Wayland support
- Package for distribution

## Conclusion

This Breakout implementation demonstrates professional game development practices using modern Rust and ECS architecture. The modular design allows for easy extension while maintaining performance and code clarity. The separation of concerns through the ECS pattern makes the codebase maintainable and testable, serving as an excellent learning resource for game development with Bevy.

### Key Takeaways
- ECS provides clean separation of data and logic
- Bevy's system scheduling ensures correct update order
- Resource management centralizes shared state
- Proper audio/visual feedback enhances gameplay
- Debug tools are essential for development

For specific implementation details, refer to the file references provided throughout this document.