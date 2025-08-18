//! Bevy systems for game logic

use crate::components::*;
use crate::powerups::BrickDestroyedEvent;
use bevy::prelude::*;

/// Constants
pub const PADDLE_SPEED: f32 = 500.0;
pub const BALL_SPEED: f32 = 400.0;
pub const BALL_SIZE: f32 = 16.0;
pub const PADDLE_SIZE: Vec2 = Vec2::new(120.0, 20.0);
pub const BRICK_SIZE: Vec2 = Vec2::new(80.0, 30.0);
pub const WALL_THICKNESS: f32 = 10.0;
pub const BRICK_COLUMNS: usize = 10;
pub const BRICK_ROWS: usize = 6;
pub const GAP_BETWEEN_BRICKS: f32 = 5.0;

/// Move paddle based on input
pub fn paddle_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &Collider), With<Paddle>>,
    time: Res<Time>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_width = window.width();

        for (mut transform, collider) in query.iter_mut() {
            let mut direction = 0.0;

            if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
                direction -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD)
            {
                direction += 1.0;
            }

            let translation = &mut transform.translation;
            translation.x += direction * PADDLE_SPEED * time.delta_seconds();

            // Clamp paddle position using actual paddle width from collider
            let half_paddle_width = collider.size.x / 2.0;
            let x_min = -window_width / 2.0 + half_paddle_width + WALL_THICKNESS;
            let x_max = window_width / 2.0 - half_paddle_width - WALL_THICKNESS;
            translation.x = translation.x.clamp(x_min, x_max);
        }
    }
}

/// Launch ball from paddle
pub fn ball_launch_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
    mut ball_query: Query<(&mut Ball, &mut Transform)>,
    _paddle_query: Query<&Transform, (With<Paddle>, Without<Ball>)>,
) {
    if game_state.ball_attached && keyboard_input.just_pressed(KeyCode::Space) {
        // Launch all balls that are attached (velocity is zero)
        let mut any_launched = false;
        for (mut ball, _ball_transform) in ball_query.iter_mut() {
            if ball.velocity == Vec2::ZERO {
                // This ball is attached, launch it
                ball.velocity = Vec2::new(200.0, -300.0).normalize() * ball.speed;
                any_launched = true;
            }
        }

        if any_launched {
            game_state.ball_attached = false;
            info!("Ball launched");
        }
    }
}

/// Keep ball attached to paddle before launch
pub fn ball_attachment_system(
    game_state: Res<GameState>,
    mut ball_query: Query<(&Ball, &mut Transform)>,
    paddle_query: Query<&Transform, (With<Paddle>, Without<Ball>)>,
) {
    if game_state.ball_attached {
        if let Ok(paddle_transform) = paddle_query.get_single() {
            // Keep all balls with zero velocity attached to paddle
            for (ball, mut ball_transform) in ball_query.iter_mut() {
                if ball.velocity == Vec2::ZERO {
                    ball_transform.translation.x = paddle_transform.translation.x;
                    ball_transform.translation.y = paddle_transform.translation.y + 30.0;
                }
            }
        }
    }
}

/// Move ball based on velocity
pub fn ball_movement_system(
    mut ball_query: Query<(&Ball, &mut Transform)>,
    time: Res<Time>,
    game_state: Res<GameState>,
) {
    if !game_state.ball_attached {
        for (ball, mut transform) in ball_query.iter_mut() {
            transform.translation.x += ball.velocity.x * time.delta_seconds();
            transform.translation.y += ball.velocity.y * time.delta_seconds();
        }
    }
}

/// Handle ball collision with walls
pub fn ball_wall_collision_system(
    mut ball_query: Query<(&mut Ball, &Transform)>,
    window: Query<&Window>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
) {
    if let Ok(window) = window.get_single() {
        let window_width = window.width();
        let window_height = window.height();

        for (mut ball, transform) in ball_query.iter_mut() {
            let ball_x = transform.translation.x;
            let ball_y = transform.translation.y;

            // Check left and right walls
            if ball_x - ball.radius <= -window_width / 2.0 + WALL_THICKNESS {
                ball.velocity.x = ball.velocity.x.abs();
                sound_events.send(crate::audio::SoundEvent::BallHitWall);
            } else if ball_x + ball.radius >= window_width / 2.0 - WALL_THICKNESS {
                ball.velocity.x = -ball.velocity.x.abs();
                sound_events.send(crate::audio::SoundEvent::BallHitWall);
            }

            // Check top wall (accounting for 50px header)
            if ball_y + ball.radius >= window_height / 2.0 - 50.0 - WALL_THICKNESS {
                ball.velocity.y = -ball.velocity.y.abs();
                sound_events.send(crate::audio::SoundEvent::BallHitWall);
            }
        }
    }
}

/// Handle ball collision with paddle
pub fn ball_paddle_collision_system(
    mut ball_query: Query<(&mut Ball, &Transform), Without<Paddle>>,
    paddle_query: Query<(&Transform, &Collider), With<Paddle>>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
) {
    for (mut ball, ball_transform) in ball_query.iter_mut() {
        let ball_pos = ball_transform.translation.truncate();

        for (paddle_transform, collider) in paddle_query.iter() {
            let paddle_pos = paddle_transform.translation.truncate();
            let paddle_size = collider.size;

            // Check if ball collides with paddle
            let collision = ball_pos.x + ball.radius > paddle_pos.x - paddle_size.x / 2.0
                && ball_pos.x - ball.radius < paddle_pos.x + paddle_size.x / 2.0
                && ball_pos.y - ball.radius < paddle_pos.y + paddle_size.y / 2.0
                && ball_pos.y + ball.radius > paddle_pos.y - paddle_size.y / 2.0;

            if collision && ball.velocity.y < 0.0 {
                // Calculate relative hit position (-1 to 1)
                let relative_intersect_x = (ball_pos.x - paddle_pos.x) / (paddle_size.x / 2.0);
                let clamped = relative_intersect_x.clamp(-1.0, 1.0);

                // Calculate bounce angle (max 75 degrees)
                let max_bounce_angle = std::f32::consts::FRAC_PI_3; // 60 degrees
                let bounce_angle = clamped * max_bounce_angle;

                // Set new velocity
                let speed = ball.velocity.length();
                ball.velocity.x = speed * bounce_angle.sin();
                ball.velocity.y = speed * bounce_angle.cos().abs();

                // Play sound
                sound_events.send(crate::audio::SoundEvent::BallHitPaddle);
            }
        }
    }
}

/// Handle ball collision with bricks - WITH POWERUP SUPPORT
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn ball_brick_collision_system(
    mut commands: Commands,
    mut ball_query: Query<(&mut Ball, &mut Transform, Option<&mut FireBall>), Without<Brick>>,
    mut brick_query: Query<(
        Entity,
        &Transform,
        &mut Brick,
        &Collider,
        &mut Handle<Image>,
        Option<&FrozenBrick>,
        Option<&mut Sprite>,
    )>,
    mut game_state: ResMut<GameState>,
    textures: Option<Res<crate::assets::GameTextures>>,
    mut brick_destroy_events: EventWriter<BrickDestroyedEvent>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
    active_powerups: Query<&ActivePowerup>,
) {
    // Check if frost powerup is active
    let has_frost = active_powerups
        .iter()
        .any(|p| p.powerup_type == PowerupType::FrostCoin);

    for (mut ball, mut ball_transform, mut fire_ball) in ball_query.iter_mut() {
        let ball_pos = ball_transform.translation.truncate();
        let ball_radius = ball.radius;

        // Track if we've already hit a brick this frame (unless it's a fire ball)
        let mut brick_hit = false;

        for (
            brick_entity,
            brick_transform,
            mut brick,
            collider,
            mut texture_handle,
            frozen,
            mut sprite,
        ) in brick_query.iter_mut()
        {
            if brick_hit && fire_ball.is_none() {
                break; // Only process one brick collision per frame for normal balls
            }

            // Check if fire ball has already hit this brick
            if let Some(ref mut fb) = fire_ball {
                if fb.hit_bricks.contains(&brick_entity) {
                    continue; // Skip bricks already hit by this fire ball
                }
            }

            let brick_pos = brick_transform.translation.truncate();
            let half_size = collider.size / 2.0;

            // Calculate closest point on brick to ball center
            let closest_x = ball_pos
                .x
                .clamp(brick_pos.x - half_size.x, brick_pos.x + half_size.x);
            let closest_y = ball_pos
                .y
                .clamp(brick_pos.y - half_size.y, brick_pos.y + half_size.y);

            // Check if ball collides with brick
            let distance = Vec2::new(ball_pos.x - closest_x, ball_pos.y - closest_y).length();

            if distance < ball_radius {
                brick_hit = true;

                // Track that fire ball has hit this brick
                if let Some(ref mut fb) = fire_ball {
                    fb.hit_bricks.push(brick_entity);
                }

                // Only bounce normal balls
                if fire_ball.is_none() {
                    // Calculate which side of the brick was hit more accurately
                    let ball_from_brick = ball_pos - brick_pos;

                    // Calculate overlap depths for each axis
                    let x_overlap = half_size.x + ball_radius - ball_from_brick.x.abs();
                    let y_overlap = half_size.y + ball_radius - ball_from_brick.y.abs();

                    // Determine collision side based on minimum overlap
                    if x_overlap < y_overlap {
                        // Hit from left or right
                        ball.velocity.x = -ball.velocity.x;

                        // Push ball out of brick
                        if ball_from_brick.x > 0.0 {
                            ball_transform.translation.x = brick_pos.x + half_size.x + ball_radius;
                        } else {
                            ball_transform.translation.x = brick_pos.x - half_size.x - ball_radius;
                        }
                    } else {
                        // Hit from top or bottom
                        ball.velocity.y = -ball.velocity.y;

                        // Push ball out of brick
                        if ball_from_brick.y > 0.0 {
                            ball_transform.translation.y = brick_pos.y + half_size.y + ball_radius;
                        } else {
                            ball_transform.translation.y = brick_pos.y - half_size.y - ball_radius;
                        }
                    }
                }

                // Damage brick
                let damage = if fire_ball.is_some() {
                    1 // Fire balls always do 1 damage
                } else if frozen.is_some() {
                    brick.health // Frozen bricks are destroyed in one hit
                } else {
                    1 // Normal damage
                };

                brick.health = (brick.health - damage).max(0);

                // Apply frost effect to brick if powerup is active
                if has_frost && brick.health > 0 && frozen.is_none() {
                    commands.entity(brick_entity).insert(FrozenBrick);
                    // Add blue tint to frozen brick
                    if let Some(ref mut sprite) = sprite {
                        sprite.color = Color::srgb(0.5, 0.8, 1.0); // Light blue tint
                    }
                }

                if brick.health <= 0 {
                    // Brick destroyed - remove it and add score
                    let brick_pos_2d = brick_transform.translation.truncate();
                    commands.entity(brick_entity).despawn();
                    game_state.score += brick.points;
                    info!(
                        "Brick destroyed! Points: {}, Total score: {}",
                        brick.points, game_state.score
                    );

                    // Send brick destroyed event for powerup spawning
                    brick_destroy_events.send(BrickDestroyedEvent {
                        position: brick_pos_2d,
                    });

                    // Play destroy sound
                    sound_events.send(crate::audio::SoundEvent::BrickDestroy);
                } else {
                    // Update brick texture based on new health
                    if let Some(ref textures) = textures {
                        let new_brick_type = BrickType::from_health(brick.health);
                        *texture_handle = textures.get_brick_texture(new_brick_type);
                    }

                    // Play hit sound
                    sound_events.send(crate::audio::SoundEvent::BrickHit);
                }

                // Slightly increase ball speed (only for normal balls)
                if fire_ball.is_none() {
                    let speed = ball.velocity.length();
                    ball.velocity = ball.velocity.normalize() * (speed + 2.0).min(600.0);
                }
            }
        }
    }
}

/// Check if ball is lost
pub fn ball_lost_system(
    mut commands: Commands,
    mut ball_query: Query<(Entity, &mut Ball, &mut Transform)>,
    mut game_state: ResMut<GameState>,
    window: Query<&Window>,
    paddle_query: Query<&Transform, (With<Paddle>, Without<Ball>)>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
) {
    if let Ok(window) = window.get_single() {
        let window_height = window.height();
        let ball_count = ball_query.iter().count();
        let mut balls_to_remove = Vec::new();

        for (entity, mut ball, mut ball_transform) in ball_query.iter_mut() {
            if ball_transform.translation.y < -window_height / 2.0 {
                if ball_count > 1 {
                    // Multiple balls - just remove this one
                    balls_to_remove.push(entity);
                } else {
                    // Last ball - lose a life
                    game_state.lives = game_state.lives.saturating_sub(1);
                    sound_events.send(crate::audio::SoundEvent::LifeLost);
                    info!("Life lost! Lives remaining: {}", game_state.lives);

                    if game_state.lives > 0 {
                        // Reset ball to paddle
                        game_state.ball_attached = true;
                        ball.velocity = Vec2::ZERO;

                        if let Ok(paddle_transform) = paddle_query.get_single() {
                            ball_transform.translation.x = paddle_transform.translation.x;
                            ball_transform.translation.y = paddle_transform.translation.y + 30.0;
                        }
                    }
                }
            }
        }

        // Remove extra balls that fell off screen
        for entity in balls_to_remove {
            commands.entity(entity).despawn();
        }
    }
}

/// Update UI text and hearts
pub fn update_ui_system(
    mut commands: Commands,
    game_state: Res<GameState>,
    mut score_query: Query<&mut Text, (With<ScoreboardUi>, Without<LevelUi>)>,
    mut level_query: Query<&mut Text, (With<LevelUi>, Without<ScoreboardUi>)>,
    mut lives_container: Query<(Entity, &Children), With<LivesUi>>,
    textures: Option<Res<crate::assets::GameTextures>>,
) {
    for mut text in score_query.iter_mut() {
        text.sections[0].value = format!("Score: {}", game_state.score);
    }

    for mut text in level_query.iter_mut() {
        text.sections[0].value = format!("Level: {}", game_state.level);
    }

    // Update hearts for lives
    if let Ok((container_entity, children)) = lives_container.get_single_mut() {
        // Clear existing hearts
        for &child in children.iter() {
            commands.entity(child).despawn_recursive();
        }

        // Add new hearts
        if let Some(ref textures) = textures {
            commands.entity(container_entity).with_children(|parent| {
                for i in 0..3 {
                    let heart_texture = if i < game_state.lives {
                        textures.ui.heart_full.clone()
                    } else {
                        textures.ui.heart_empty.clone()
                    };

                    parent.spawn(ImageBundle {
                        image: UiImage::new(heart_texture),
                        style: Style {
                            width: Val::Px(30.0),
                            height: Val::Px(30.0),
                            margin: UiRect::right(Val::Px(5.0)),
                            ..default()
                        },
                        ..default()
                    });
                }
            });
        }
    }
}

/// Check win/lose conditions and level progression
#[allow(clippy::too_many_arguments)]
pub fn check_game_status_system(
    mut game_state: ResMut<GameState>,
    brick_query: Query<&Brick>,
    mut next_state: ResMut<NextState<GameStatus>>,
    mut commands: Commands,
    mut ball_query: Query<(Entity, &mut Ball), With<Ball>>,
    paddle_query: Query<Entity, With<Paddle>>,
    textures: Option<Res<crate::assets::GameTextures>>,
    window: Query<&Window>,
    mut sound_events: EventWriter<crate::audio::SoundEvent>,
) {
    if game_state.lives == 0 {
        next_state.set(GameStatus::GameOver);
        sound_events.send(crate::audio::SoundEvent::GameOver);
        info!("Game Over! Final score: {}", game_state.score);
    } else if brick_query.is_empty() {
        // Level completed!
        if game_state.level >= 5 {
            // Victory after level 5
            next_state.set(GameStatus::Victory);
            sound_events.send(crate::audio::SoundEvent::Victory);
            info!(
                "Victory! All levels completed! Final score: {}",
                game_state.score
            );
        } else {
            // Progress to next level
            game_state.level += 1;
            info!(
                "Level {} completed! Advancing to level {}",
                game_state.level - 1,
                game_state.level
            );

            // Reset ball to paddle
            game_state.ball_attached = true;

            // Respawn ball position (keep existing entities, just reset position)
            if let Ok(window) = window.get_single() {
                let window_height = window.height();

                // Remove extra balls and reset the main ball
                let mut first_ball = true;
                for (entity, mut ball) in ball_query.iter_mut() {
                    if first_ball {
                        // Keep the first ball, reset its state
                        ball.velocity = Vec2::ZERO; // Reset velocity so ball is attached
                        commands.entity(entity).insert(Transform::from_xyz(
                            0.0,
                            -window_height / 2.0 + 80.0,
                            1.0,
                        ));
                        first_ball = false;
                    } else {
                        // Remove extra balls from multi-ball powerup
                        commands.entity(entity).despawn();
                    }
                }

                // Reset paddle position
                for entity in paddle_query.iter() {
                    commands.entity(entity).insert(Transform::from_xyz(
                        0.0,
                        -window_height / 2.0 + 50.0,
                        0.0,
                    ));
                }

                // Spawn new bricks for next level
                if let Some(textures) = textures {
                    crate::setup::spawn_bricks_for_level(
                        &mut commands,
                        &textures,
                        game_state.level,
                    );
                }
            }
        }
    }
}

/// Handle pause input
pub fn pause_system(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameStatus>>,
    mut next_state: ResMut<NextState<GameStatus>>,
    paused_query: Query<Entity, With<PausedUi>>,
    audio_settings: Res<crate::audio::AudioSettings>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        match state.get() {
            GameStatus::Playing => {
                next_state.set(GameStatus::Paused);
                // Show paused menu with sound options
                commands
                    .spawn((
                        NodeBundle {
                            style: Style {
                                position_type: PositionType::Absolute,
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            ..default()
                        },
                        PausedUi,
                    ))
                    .with_children(|parent| {
                        parent
                            .spawn(NodeBundle {
                                style: Style {
                                    padding: UiRect::all(Val::Px(30.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
                                ..default()
                            })
                            .with_children(|inner| {
                                // Title
                                inner.spawn(
                                    TextBundle::from_section(
                                        "PAUSED",
                                        TextStyle {
                                            font_size: 60.0,
                                            color: Color::WHITE,
                                            ..default()
                                        },
                                    )
                                    .with_text_justify(JustifyText::Center),
                                );

                                // Spacer
                                inner.spawn(NodeBundle {
                                    style: Style {
                                        height: Val::Px(40.0),
                                        ..default()
                                    },
                                    ..default()
                                });

                                // Sound Options
                                inner.spawn(
                                    TextBundle::from_section(
                                        format!(
                                            "Sound Options:\n\n\
                                    [M] Music: {}\n\
                                    [S] Sound Effects: {}\n\n\
                                    Press P to Resume\n\
                                    Press ESC to Quit",
                                            if audio_settings.music_enabled {
                                                "ON"
                                            } else {
                                                "OFF"
                                            },
                                            if audio_settings.sfx_enabled {
                                                "ON"
                                            } else {
                                                "OFF"
                                            }
                                        ),
                                        TextStyle {
                                            font_size: 30.0,
                                            color: Color::WHITE,
                                            ..default()
                                        },
                                    )
                                    .with_text_justify(JustifyText::Center),
                                );
                            });
                    });
            }
            GameStatus::Paused => {
                next_state.set(GameStatus::Playing);
                // Remove paused text
                for entity in paused_query.iter() {
                    commands.entity(entity).despawn_recursive();
                }
            }
            _ => {}
        }
    }
}
