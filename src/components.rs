//! Core ECS components for the Breakout game.
//!
//! This module defines all the components used in the Entity Component System (ECS)
//! architecture, including game entities (ball, paddle, bricks), UI elements,
//! powerups, and game state management.

use bevy::prelude::*;

/// Ball entity component containing physics properties.
///
/// The ball is the primary gameplay element that bounces around the screen,
/// destroying bricks and interacting with the paddle.
#[derive(Component)]
pub struct Ball {
    /// Current velocity vector (direction and speed)
    pub velocity: Vec2,
    /// Base movement speed in pixels per second
    pub speed: f32,
    /// Collision radius for circular collision detection
    pub radius: f32,
}

impl Default for Ball {
    fn default() -> Self {
        Self {
            velocity: Vec2::new(0.0, 0.0),
            speed: 400.0,
            radius: 8.0,
        }
    }
}

/// Paddle entity component controlled by the player.
///
/// The paddle moves horizontally at the bottom of the screen
/// and is used to bounce the ball back into play.
#[derive(Component, Default)]
pub struct Paddle {}

/// Brick entity component with health and scoring properties.
///
/// Bricks are the targets that players must destroy to progress.
/// Different brick types have varying health and point values.
#[derive(Component)]
pub struct Brick {
    /// Current health (hits remaining before destruction)
    pub health: i32,
    /// Initial health value (used for visual state)
    pub _max_health: i32,
    /// Points awarded when brick is destroyed
    pub points: u32,
}

/// Brick type enumeration mapping health to visual appearance.
///
/// Each brick type has a distinct color and requires a different
/// number of hits to destroy, creating gameplay variety.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BrickType {
    Red = 1,    // 1 hit - 10 points
    Orange = 2, // 2 hits - 20 points
    Yellow = 3, // 3 hits - 30 points
    Green = 4,  // 4 hits - 40 points
    Blue = 5,   // 5 hits - 50 points
    Purple = 6, // 6 hits - 60 points
}

impl BrickType {
    pub fn from_health(health: i32) -> Self {
        match health {
            1 => BrickType::Red,
            2 => BrickType::Orange,
            3 => BrickType::Yellow,
            4 => BrickType::Green,
            5 => BrickType::Blue,
            _ => BrickType::Purple,
        }
    }
}

/// Collision detection component for rectangular entities.
///
/// Used for AABB (Axis-Aligned Bounding Box) collision detection
/// between game entities.
#[derive(Component)]
pub struct Collider {
    /// Width and height of the collision box
    pub size: Vec2,
}

/// Global game state resource tracking gameplay progress.
///
/// Maintains persistent game data across frames including
/// score, lives, current level, and ball state.
#[derive(Resource, Default)]
pub struct GameState {
    /// Current player score
    pub score: u32,
    /// Remaining lives (balls)
    pub lives: u32,
    /// Current level (1-5)
    pub level: u32,
    /// Whether ball is attached to paddle (pre-launch)
    pub ball_attached: bool,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            score: 0,
            lives: 3,
            level: 1,
            ball_attached: true,
        }
    }
}

/// Game state machine states for managing game flow.
///
/// Controls which systems run and what UI is displayed
/// based on the current game phase.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameStatus {
    #[default]
    Menu, // Main menu screen
    Playing,  // Active gameplay
    Paused,   // Game paused (P key)
    GameOver, // All lives lost
    Victory,  // All levels completed
}

/// Scoreboard UI component
#[derive(Component)]
pub struct ScoreboardUi;

/// Lives UI component
#[derive(Component)]
pub struct LivesUi;

/// Level UI component
#[derive(Component)]
pub struct LevelUi;

/// Menu UI marker
#[derive(Component)]
pub struct MenuUi;

/// Game Over UI marker
#[derive(Component)]
pub struct GameOverUi;

/// Victory UI marker
#[derive(Component)]
pub struct VictoryUi;

/// Wall component for boundaries
#[derive(Component, Debug, PartialEq)]
pub enum Wall {
    Left,
    Right,
    Top,
}

/// Bundle for wall entities
#[derive(Bundle)]
pub struct WallBundle {
    pub wall: Wall,
    pub sprite: SpriteBundle,
    pub collider: Collider,
}

/// Available powerup types with unique gameplay effects.
///
/// Powerups drop randomly when bricks are destroyed (30% chance)
/// and provide temporary or instant gameplay enhancements.
#[derive(Debug, Clone, Copy, PartialEq, Component)]
pub enum PowerupType {
    /// Fire mode - Ball passes through bricks, dealing 1 damage each
    FireCoin,
    /// Frost mode - Freezes bricks, making them breakable in one hit
    FrostCoin,
    /// Speed boost - Increases ball velocity by 50%
    SpeedCoin,
    /// Multi-ball - Spawns an additional ball immediately
    MultiBall,
    /// Wide paddle - Increases paddle width by 50% for 10 seconds
    WidePaddle,
    /// Paddle speed - Doubles paddle movement speed for 10 seconds
    PaddleSpeed,
}

/// Powerup entity component for falling collectibles.
///
/// Spawned when bricks are destroyed, falls downward
/// and is collected when it touches the paddle.
#[derive(Component)]
pub struct Powerup {
    /// Type of powerup effect
    pub powerup_type: PowerupType,
    /// Falling speed in pixels per second
    pub falling_speed: f32,
}

impl Default for Powerup {
    fn default() -> Self {
        Self {
            powerup_type: PowerupType::FireCoin,
            falling_speed: 150.0,
        }
    }
}

/// Tracks active powerup effects with duration.
///
/// Applied to a persistent entity to manage timed powerup effects.
/// Some powerups can stack (e.g., speed boosts).
#[derive(Component)]
pub struct ActivePowerup {
    /// Type of active powerup
    pub powerup_type: PowerupType,
    /// Remaining duration in seconds
    pub duration: f32,
    /// Number of stacked effects (for cumulative powerups)
    pub stacks: u32,
}

/// Marker component for bricks affected by frost powerup.
///
/// Frozen bricks break in one hit regardless of remaining health.
#[derive(Component)]
pub struct FrozenBrick;

/// Component for balls with fire powerup effect.
///
/// Fire balls pass through bricks instead of bouncing,
/// dealing 1 damage to each brick they pass through.
#[derive(Component)]
pub struct FireBall {
    /// Tracks which bricks have been hit to prevent double damage
    pub hit_bricks: Vec<Entity>,
}

/// Powerup UI marker
#[derive(Component)]
pub struct PowerupUi;

/// Paused UI marker
#[derive(Component)]
pub struct PausedUi;
