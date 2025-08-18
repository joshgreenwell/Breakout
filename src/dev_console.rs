//! Developer console for testing and debugging
//!
//! Numpad key mappings:
//! - Numpad 1-6: Spawn powerups (Fire, Frost, Speed, MultiBall, Wide, PaddleSpeed)
//! - Numpad 7: Previous level
//! - Numpad 8: Next level
//! - Numpad 9: Add life
//! - Numpad 0: Remove life
//! - Numpad +: Add 1000 score
//! - Numpad -: Clear all powerups
//! - Numpad *: Kill all balls (trigger life lost)
//! - Numpad /: Destroy random brick
//! - Numpad Enter: Win current level instantly
//! - Numpad .: Toggle invincibility

use crate::components::*;
use crate::components::{Powerup, PowerupType};
use bevy::prelude::*;
// use crate::systems::BALL_SIZE;  // Currently unused
use crate::audio::SoundEvent;

/// Resource to track developer mode settings
#[derive(Resource, Default)]
pub struct DevConsole {
    pub enabled: bool,
    pub invincible: bool,
    pub last_command: Option<String>,
    pub command_timer: f32,
}

/// Component for dev console UI display
#[derive(Component)]
pub struct DevConsoleUi;

/// Initialize the developer console
pub fn init_dev_console(mut commands: Commands) {
    commands.insert_resource(DevConsole {
        enabled: true, // Always enabled for development
        invincible: false,
        last_command: None,
        command_timer: 0.0,
    });
}

/// Handle developer console input
#[allow(clippy::too_many_arguments)]
pub fn handle_dev_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut dev_console: ResMut<DevConsole>,
    mut game_state: ResMut<GameState>,
    mut next_state: ResMut<NextState<GameStatus>>,
    game_status: Res<State<GameStatus>>,
    paddle_query: Query<&Transform, With<Paddle>>,
    mut ball_query: Query<(Entity, &mut Ball, &mut Transform), Without<Paddle>>,
    brick_query: Query<Entity, With<Brick>>,
    powerup_query: Query<Entity, With<Powerup>>,
    _asset_server: Res<AssetServer>,
    mut sound_events: EventWriter<SoundEvent>,
    window: Query<&Window>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    // Only work in Playing state
    if *game_status.get() != GameStatus::Playing {
        return;
    }

    if !dev_console.enabled {
        return;
    }

    let mut command_executed = None;

    // Spawn powerups (Numpad 1-6)
    if keyboard.just_pressed(KeyCode::Numpad1) {
        spawn_powerup(
            &mut commands,
            PowerupType::FireCoin,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Fire Coin".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    if keyboard.just_pressed(KeyCode::Numpad2) {
        spawn_powerup(
            &mut commands,
            PowerupType::FrostCoin,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Frost Coin".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    if keyboard.just_pressed(KeyCode::Numpad3) {
        spawn_powerup(
            &mut commands,
            PowerupType::SpeedCoin,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Speed Coin".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    if keyboard.just_pressed(KeyCode::Numpad4) {
        spawn_powerup(
            &mut commands,
            PowerupType::MultiBall,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Multi Ball".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    if keyboard.just_pressed(KeyCode::Numpad5) {
        spawn_powerup(
            &mut commands,
            PowerupType::WidePaddle,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Wide Paddle".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    if keyboard.just_pressed(KeyCode::Numpad6) {
        spawn_powerup(
            &mut commands,
            PowerupType::PaddleSpeed,
            &paddle_query,
            &textures,
        );
        command_executed = Some("Spawned Paddle Speed".to_string());
        sound_events.send(SoundEvent::PowerupCollect);
    }

    // Level navigation
    if keyboard.just_pressed(KeyCode::Numpad7)
        && game_state.level > 1 {
            game_state.level -= 1;
            reload_level(&mut commands, &mut game_state, &brick_query, &textures);
            command_executed = Some(format!("Level set to {}", game_state.level));
        }

    if keyboard.just_pressed(KeyCode::Numpad8) {
        game_state.level += 1;
        reload_level(&mut commands, &mut game_state, &brick_query, &textures);
        command_executed = Some(format!("Level set to {}", game_state.level));
    }

    // Life management
    if keyboard.just_pressed(KeyCode::Numpad9) {
        game_state.lives += 1;
        command_executed = Some(format!("Lives: {}", game_state.lives));
    }

    if keyboard.just_pressed(KeyCode::Numpad0)
        && game_state.lives > 0 {
            game_state.lives -= 1;
            command_executed = Some(format!("Lives: {}", game_state.lives));
            if game_state.lives == 0 {
                next_state.set(GameStatus::GameOver);
                sound_events.send(SoundEvent::GameOver);
            }
        }

    // Score manipulation
    if keyboard.just_pressed(KeyCode::NumpadAdd) {
        game_state.score += 1000;
        command_executed = Some(format!("Score: {}", game_state.score));
    }

    // Clear all powerups
    if keyboard.just_pressed(KeyCode::NumpadSubtract) {
        for entity in powerup_query.iter() {
            commands.entity(entity).despawn();
        }
        // Also remove active powerup effects
        if let Some(textures) = textures.as_ref() {
            for (entity, _ball, _transform) in ball_query.iter_mut() {
                // Remove fire/frost effects
                commands
                    .entity(entity)
                    .remove::<crate::components::FireBall>();
                commands
                    .entity(entity)
                    .remove::<crate::powerups::FrostBall>();
                // Reset ball texture
                commands.entity(entity).insert(textures.ball.clone());
            }
        }
        command_executed = Some("Cleared all powerups".to_string());
    }

    // Kill all balls
    if keyboard.just_pressed(KeyCode::NumpadMultiply) {
        if let Ok(window) = window.get_single() {
            let window_height = window.height();
            for (_entity, _ball, mut transform) in ball_query.iter_mut() {
                // Move ball below screen to trigger life lost
                transform.translation.y = -window_height;
            }
            command_executed = Some("Killed all balls".to_string());
        }
    }

    // Destroy random brick
    if keyboard.just_pressed(KeyCode::NumpadDivide) {
        let bricks: Vec<Entity> = brick_query.iter().collect();
        if !bricks.is_empty() {
            let random_index = (rand::random::<f32>() * bricks.len() as f32) as usize;
            if let Some(brick) = bricks.get(random_index) {
                commands.entity(*brick).despawn();
                sound_events.send(SoundEvent::BrickDestroy);
                command_executed = Some("Destroyed random brick".to_string());
            }
        }
    }

    // Win level instantly
    if keyboard.just_pressed(KeyCode::NumpadEnter) {
        // Destroy all remaining bricks
        for brick in brick_query.iter() {
            commands.entity(brick).despawn();
        }
        command_executed = Some("Instant win!".to_string());
        // The check_game_status_system will handle the victory
    }

    // Toggle invincibility
    if keyboard.just_pressed(KeyCode::NumpadDecimal) {
        dev_console.invincible = !dev_console.invincible;
        command_executed = Some(format!(
            "Invincibility: {}",
            if dev_console.invincible { "ON" } else { "OFF" }
        ));
    }

    // Update the last command display
    if let Some(cmd) = command_executed {
        dev_console.last_command = Some(cmd);
        dev_console.command_timer = 2.0; // Show for 2 seconds
    }
}

/// Helper function to spawn a powerup at paddle position
fn spawn_powerup(
    commands: &mut Commands,
    powerup_type: PowerupType,
    paddle_query: &Query<&Transform, With<Paddle>>,
    textures: &Option<Res<crate::assets::GameTextures>>,
) {
    if let Ok(paddle_transform) = paddle_query.get_single() {
        let spawn_pos = Vec3::new(
            paddle_transform.translation.x,
            paddle_transform.translation.y + 100.0, // Spawn above paddle
            1.0,
        );

        let texture = textures
            .as_ref().map(|t| t.get_powerup_texture(powerup_type))
            .unwrap_or_default();

        commands.spawn((
            Powerup {
                powerup_type,
                falling_speed: 150.0,
            },
            SpriteBundle {
                texture,
                transform: Transform::from_translation(spawn_pos),
                sprite: Sprite {
                    custom_size: Some(Vec2::new(30.0, 30.0)),
                    ..default()
                },
                ..default()
            },
            Collider {
                size: Vec2::new(30.0, 30.0),
            },
        ));
    }
}

/// Helper function to reload the current level
fn reload_level(
    commands: &mut Commands,
    game_state: &mut GameState,
    brick_query: &Query<Entity, With<Brick>>,
    textures: &Option<Res<crate::assets::GameTextures>>,
) {
    // Clear existing bricks
    for brick in brick_query.iter() {
        commands.entity(brick).despawn();
    }

    // Spawn new bricks for the level
    if let Some(textures) = textures.as_ref() {
        crate::setup::spawn_bricks_for_level(commands, textures, game_state.level);
    }
}

/// Update dev console UI display
pub fn update_dev_console_ui(
    mut commands: Commands,
    mut dev_console: ResMut<DevConsole>,
    time: Res<Time>,
    ui_query: Query<Entity, With<DevConsoleUi>>,
    game_status: Res<State<GameStatus>>,
) {
    // Only show in Playing state
    if *game_status.get() != GameStatus::Playing {
        for entity in ui_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        return;
    }

    // Update timer
    if dev_console.command_timer > 0.0 {
        dev_console.command_timer -= time.delta_seconds();

        // Remove UI when timer expires
        if dev_console.command_timer <= 0.0 {
            dev_console.last_command = None;
            for entity in ui_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
        }
    }

    // Display command feedback
    if let Some(ref command) = dev_console.last_command {
        // Remove old UI
        for entity in ui_query.iter() {
            commands.entity(entity).despawn_recursive();
        }

        // Create new UI
        commands
            .spawn((
                NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(20.0),
                        left: Val::Percent(45.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                    ..default()
                },
                DevConsoleUi,
            ))
            .with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    format!("[DEV] {command}"),
                    TextStyle {
                        font_size: 20.0,
                        color: Color::srgb(0.5, 1.0, 0.5),
                        ..default()
                    },
                ));
            });
    }
}

/// System to apply invincibility (prevent ball loss)
pub fn apply_invincibility_system(
    dev_console: Res<DevConsole>,
    mut ball_query: Query<&mut Transform, With<Ball>>,
    window: Query<&Window>,
) {
    if !dev_console.invincible {
        return;
    }

    if let Ok(window) = window.get_single() {
        let window_height = window.height();
        let min_y = -window_height / 2.0 + 100.0;

        for mut transform in ball_query.iter_mut() {
            // Keep ball from going too low
            if transform.translation.y < min_y {
                transform.translation.y = min_y;
            }
        }
    }
}

/// Display help text for developer console
pub fn setup_dev_help_text(mut commands: Commands) {
    // Create help text in bottom-left corner
    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            bottom: Val::Px(60.0),
            ..default()
        },
        ..default()
    })
    .with_children(|parent| {
        parent.spawn(TextBundle::from_section(
            "[DEV MODE] Numpad: 1-6 Powerups | 7/8 Level | 9/0 Lives | + Score | - Clear | * Kill | / Destroy | Enter Win | . Invincible",
            TextStyle {
                font_size: 12.0,
                color: Color::srgba(0.7, 0.7, 0.7, 0.5),
                ..default()
            },
        ));
    });
}
