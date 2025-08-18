//! Powerup systems for Breakout game

use crate::components::*;
use crate::systems::*;
use bevy::prelude::*;
use rand::Rng;

/// Marker for frost-powered balls
#[derive(Component)]
pub struct FrostBall;

/// Marker component for powerups that have been collected (to avoid double despawn)
#[derive(Component)]
pub struct CollectedPowerup;

/// Spawn a powerup when a brick is destroyed
pub fn spawn_powerup_system(
    mut commands: Commands,
    mut brick_destroy_events: EventReader<BrickDestroyedEvent>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    for event in brick_destroy_events.read() {
        // 30% chance to spawn a powerup
        let mut rng = rand::thread_rng();
        if rng.gen_bool(0.3) {
            // Random powerup type
            let powerup_type = match rng.gen_range(0..6) {
                0 => PowerupType::FireCoin,
                1 => PowerupType::FrostCoin,
                2 => PowerupType::SpeedCoin,
                3 => PowerupType::MultiBall,
                4 => PowerupType::WidePaddle,
                _ => PowerupType::PaddleSpeed,
            };

            if let Some(ref textures) = textures {
                commands.spawn((
                    Powerup {
                        powerup_type,
                        falling_speed: 150.0,
                    },
                    SpriteBundle {
                        texture: textures.get_powerup_texture(powerup_type),
                        sprite: Sprite {
                            custom_size: Some(Vec2::new(32.0, 32.0)),
                            ..default()
                        },
                        transform: Transform::from_xyz(event.position.x, event.position.y, 2.0),
                        ..default()
                    },
                    Collider {
                        size: Vec2::new(32.0, 32.0),
                    },
                ));
            }
        }
    }
}

/// Move powerups downward
pub fn powerup_movement_system(
    mut powerup_query: Query<(&Powerup, &mut Transform)>,
    time: Res<Time>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_height = window.height();

        for (powerup, mut transform) in powerup_query.iter_mut() {
            transform.translation.y -= powerup.falling_speed * time.delta_seconds();

            // Remove powerups that fall off screen
            if transform.translation.y < -window_height / 2.0 - 50.0 {
                // Will be despawned in cleanup system
            }
        }
    }
}

/// Handle powerup collection by paddle
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn powerup_collection_system(
    mut commands: Commands,
    powerup_query: Query<(Entity, &Powerup, &Transform, &Collider), Without<CollectedPowerup>>,
    paddle_query: Query<(&Transform, &Collider), (With<Paddle>, Without<Powerup>)>,
    mut active_powerups: Query<&mut ActivePowerup>,
    ball_query: Query<(&Ball, &Transform)>,
    textures: Option<Res<crate::assets::GameTextures>>,
    window: Query<&Window>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
    _game_state: Res<GameState>,
) {
    for (powerup_entity, powerup, powerup_transform, powerup_collider) in powerup_query.iter() {
        let powerup_pos = powerup_transform.translation.truncate();

        for (paddle_transform, paddle_collider) in paddle_query.iter() {
            let paddle_pos = paddle_transform.translation.truncate();

            // Check collision
            let collision = powerup_pos.x + powerup_collider.size.x / 2.0
                > paddle_pos.x - paddle_collider.size.x / 2.0
                && powerup_pos.x - powerup_collider.size.x / 2.0
                    < paddle_pos.x + paddle_collider.size.x / 2.0
                && powerup_pos.y - powerup_collider.size.y / 2.0
                    < paddle_pos.y + paddle_collider.size.y / 2.0
                && powerup_pos.y + powerup_collider.size.y / 2.0
                    > paddle_pos.y - paddle_collider.size.y / 2.0;

            if collision {
                // Mark the powerup as collected (will be despawned in cleanup)
                commands.entity(powerup_entity).insert(CollectedPowerup);

                // Play collection sound
                sound_events.send(crate::audio::SoundEvent::PowerupCollect);

                // Log powerup collection
                info!("Powerup collected: {:?}", powerup.powerup_type);

                // Apply powerup effect
                match powerup.powerup_type {
                    PowerupType::MultiBall => {
                        // Spawn an additional ball regardless of current ball state
                        if let Ok(window) = window.get_single() {
                            let _window_height = window.height();

                            if let Some(ref textures) = textures {
                                // Check if any balls are currently in play
                                let any_active = ball_query
                                    .iter()
                                    .any(|(ball, _)| ball.velocity.length() > 0.0);

                                if any_active {
                                    // Balls are in play - spawn new ball with velocity
                                    commands.spawn((
                                        Ball {
                                            velocity: Vec2::new(150.0, -300.0),
                                            speed: BALL_SPEED,
                                            radius: 8.0,
                                        },
                                        SpriteBundle {
                                            texture: textures.ball.clone(),
                                            sprite: Sprite {
                                                custom_size: Some(Vec2::new(BALL_SIZE, BALL_SIZE)),
                                                ..default()
                                            },
                                            transform: Transform::from_xyz(
                                                paddle_pos.x,
                                                paddle_pos.y + 30.0,
                                                1.0,
                                            ),
                                            ..default()
                                        },
                                    ));
                                } else {
                                    // All balls are attached - spawn new ball that will also be attached
                                    commands.spawn((
                                        Ball {
                                            velocity: Vec2::ZERO, // Will be launched when spacebar is pressed
                                            speed: BALL_SPEED,
                                            radius: 8.0,
                                        },
                                        SpriteBundle {
                                            texture: textures.ball.clone(),
                                            sprite: Sprite {
                                                custom_size: Some(Vec2::new(BALL_SIZE, BALL_SIZE)),
                                                ..default()
                                            },
                                            transform: Transform::from_xyz(
                                                paddle_pos.x,
                                                paddle_pos.y + 30.0,
                                                1.0,
                                            ),
                                            ..default()
                                        },
                                    ));
                                }
                            }
                        }
                    }
                    _ => {
                        // Check if this powerup is already active
                        let mut found = false;
                        for mut active in active_powerups.iter_mut() {
                            if active.powerup_type == powerup.powerup_type {
                                // Stack the powerup
                                active.stacks += 1;
                                active.duration = 10.0; // Reset duration
                                found = true;
                                break;
                            }
                        }

                        if !found {
                            // Create new active powerup
                            commands.spawn(ActivePowerup {
                                powerup_type: powerup.powerup_type,
                                duration: 10.0,
                                stacks: 1,
                            });
                        }
                    }
                }
            }
        }
    }
}

/// Update active powerup durations
pub fn update_powerup_duration_system(
    mut commands: Commands,
    mut active_powerups: Query<(Entity, &mut ActivePowerup)>,
    time: Res<Time>,
) {
    for (entity, mut powerup) in active_powerups.iter_mut() {
        powerup.duration -= time.delta_seconds();

        if powerup.duration <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Apply fire coin effect - balls pass through bricks and use fire sprite
#[allow(clippy::type_complexity)]
pub fn fire_coin_effect_system(
    mut commands: Commands,
    active_powerups: Query<&ActivePowerup>,
    mut ball_query: Query<(Entity, Option<&FireBall>, &mut Handle<Image>), With<Ball>>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    let has_fire = active_powerups
        .iter()
        .any(|p| p.powerup_type == PowerupType::FireCoin);

    for (ball_entity, fire_ball, mut texture_handle) in ball_query.iter_mut() {
        if has_fire {
            // Add fire marker if not present
            if fire_ball.is_none() {
                commands.entity(ball_entity).try_insert(FireBall {
                    hit_bricks: Vec::new(),
                });
            }
            // Update texture to fire ball
            if let Some(ref textures) = textures {
                *texture_handle = textures.ball_fire.clone();
            }
        } else {
            // Remove fire marker if present
            if fire_ball.is_some() {
                commands.entity(ball_entity).remove::<FireBall>();
            }
            // Restore normal ball texture
            if let Some(ref textures) = textures {
                *texture_handle = textures.ball.clone();
            }
        }
    }
}

/// Apply frost coin effect - mark bricks as frozen and use frost sprite
#[allow(clippy::type_complexity)]
pub fn frost_coin_effect_system(
    mut commands: Commands,
    active_powerups: Query<&ActivePowerup>,
    mut ball_query: Query<(Entity, &mut Handle<Image>, Option<&FrostBall>), With<Ball>>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    let has_frost = active_powerups
        .iter()
        .any(|p| p.powerup_type == PowerupType::FrostCoin);

    // Update ball texture and add marker when frost is active
    for (entity, mut texture_handle, frost_ball) in ball_query.iter_mut() {
        if has_frost {
            // Add frost marker if not present
            if frost_ball.is_none() {
                commands.entity(entity).try_insert(FrostBall);
            }
            // Update texture to frost ball
            if let Some(ref textures) = textures {
                *texture_handle = textures.ball_frost.clone();
            }
        } else {
            // Remove frost marker if present
            if frost_ball.is_some() {
                commands.entity(entity).remove::<FrostBall>();
            }
            // Restore normal ball texture if no fire effect active
            let has_fire = active_powerups
                .iter()
                .any(|p| p.powerup_type == PowerupType::FireCoin);
            if !has_fire {
                if let Some(ref textures) = textures {
                    *texture_handle = textures.ball.clone();
                }
            }
        }
    }
}

/// Apply speed coin effect - increase ball speed
pub fn speed_coin_effect_system(
    active_powerups: Query<&ActivePowerup>,
    mut ball_query: Query<&mut Ball>,
) {
    let speed_stacks = active_powerups
        .iter()
        .filter(|p| p.powerup_type == PowerupType::SpeedCoin)
        .map(|p| p.stacks)
        .sum::<u32>();

    for mut ball in ball_query.iter_mut() {
        // Each stack increases speed by 20%
        let base_speed = BALL_SPEED;
        let multiplier = 1.0 + (speed_stacks as f32 * 0.2);
        let target_speed = base_speed * multiplier;

        // Update ball velocity to match target speed
        let current_speed = ball.velocity.length();
        if current_speed > 0.0 {
            ball.velocity = ball.velocity.normalize() * target_speed;
        }
        ball.speed = target_speed;
    }
}

/// Apply wide paddle effect - increase paddle width
pub fn wide_paddle_effect_system(
    active_powerups: Query<&ActivePowerup>,
    mut paddle_query: Query<(&mut Sprite, &mut Collider), With<Paddle>>,
) {
    let wide_stacks = active_powerups
        .iter()
        .filter(|p| p.powerup_type == PowerupType::WidePaddle)
        .map(|p| p.stacks)
        .sum::<u32>();

    for (mut sprite, mut collider) in paddle_query.iter_mut() {
        // Each stack increases width by 50%
        let base_width = PADDLE_SIZE.x;
        let multiplier = 1.0 + (wide_stacks as f32 * 0.5);
        let new_width = base_width * multiplier;

        sprite.custom_size = Some(Vec2::new(new_width, PADDLE_SIZE.y));
        collider.size.x = new_width;
    }
}

/// Apply paddle speed effect - increase paddle movement speed
pub fn paddle_speed_effect_system(
    active_powerups: Query<&ActivePowerup>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut paddle_query: Query<&mut Transform, With<Paddle>>,
    time: Res<Time>,
    window: Query<&Window>,
) {
    let speed_stacks = active_powerups
        .iter()
        .filter(|p| p.powerup_type == PowerupType::PaddleSpeed)
        .map(|p| p.stacks)
        .sum::<u32>();

    // Each stack increases speed by 25%
    let base_speed = PADDLE_SPEED;
    let multiplier = 1.0 + (speed_stacks as f32 * 0.25);
    let current_speed = base_speed * multiplier;

    if let Ok(window) = window.get_single() {
        let window_width = window.width();

        for mut transform in paddle_query.iter_mut() {
            let mut direction = 0.0;

            if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
                direction -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD)
            {
                direction += 1.0;
            }

            if direction != 0.0 && speed_stacks > 0 {
                // Apply boosted speed (overrides normal movement)
                let translation = &mut transform.translation;
                translation.x += direction * current_speed * time.delta_seconds();

                // Clamp paddle position with current paddle width
                // Estimate based on wide paddle stacks since we can't access collider here
                let wide_stacks = active_powerups
                    .iter()
                    .filter(|p| p.powerup_type == PowerupType::WidePaddle)
                    .map(|p| p.stacks)
                    .sum::<u32>();
                let paddle_width = PADDLE_SIZE.x * (1.0 + wide_stacks as f32 * 0.5);

                let half_paddle_width = paddle_width / 2.0;
                let x_min = -window_width / 2.0 + half_paddle_width + WALL_THICKNESS;
                let x_max = window_width / 2.0 - half_paddle_width - WALL_THICKNESS;
                translation.x = translation.x.clamp(x_min, x_max);
            }
        }
    }
}

/// Clean up powerups that have fallen off screen or been collected
pub fn cleanup_powerups_system(
    mut commands: Commands,
    powerup_query: Query<(Entity, &Transform, Option<&CollectedPowerup>), With<Powerup>>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_height = window.height();

        for (entity, transform, collected) in powerup_query.iter() {
            // Despawn if collected or fallen off screen
            if collected.is_some() || transform.translation.y < -window_height / 2.0 - 50.0 {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Event for when a brick is destroyed
#[derive(Event)]
pub struct BrickDestroyedEvent {
    pub position: Vec2,
}

/// Update powerup UI
pub fn update_powerup_ui_system(
    mut commands: Commands,
    active_powerups: Query<&ActivePowerup>,
    mut powerup_ui_query: Query<Entity, With<PowerupUi>>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    // Clear existing powerup UI
    for entity in powerup_ui_query.iter_mut() {
        commands.entity(entity).despawn_recursive();
    }

    // Create new UI for active powerups
    if !active_powerups.is_empty() {
        commands
            .spawn((
                NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        right: Val::Px(10.0),
                        top: Val::Px(60.0), // Below header bar
                        flex_direction: FlexDirection::Row,
                        ..default()
                    },
                    ..default()
                },
                PowerupUi,
            ))
            .with_children(|parent| {
                for powerup in active_powerups.iter() {
                    parent
                        .spawn(NodeBundle {
                            style: Style {
                                padding: UiRect::all(Val::Px(5.0)),
                                margin: UiRect::right(Val::Px(10.0)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                            ..default()
                        })
                        .with_children(|inner| {
                            // Show powerup image
                            if let Some(ref textures) = textures {
                                inner.spawn(ImageBundle {
                                    image: UiImage::new(
                                        textures.get_powerup_texture(powerup.powerup_type),
                                    ),
                                    style: Style {
                                        width: Val::Px(32.0),
                                        height: Val::Px(32.0),
                                        ..default()
                                    },
                                    ..default()
                                });
                            }

                            // Show timer and stacks
                            inner.spawn(
                                TextBundle::from_section(
                                    format!("x{}\n{:.1}s", powerup.stacks, powerup.duration),
                                    TextStyle {
                                        font_size: 16.0,
                                        color: Color::WHITE,
                                        ..default()
                                    },
                                )
                                .with_text_justify(JustifyText::Center),
                            );
                        });
                }
            });
    }
}
