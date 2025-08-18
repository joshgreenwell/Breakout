//! Setup systems for initializing the game

use crate::components::*;
use crate::systems::*;
use bevy::prelude::*;

/// Setup camera and basic entities
pub fn setup_system(
    mut commands: Commands,
    window: Query<&Window>,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    // Camera
    commands.spawn(Camera2dBundle::default());

    if let Ok(window) = window.get_single() {
        let window_width = window.width();
        let window_height = window.height();

        // Background (dark)
        commands.spawn(SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.05, 0.05, 0.1),
                custom_size: Some(Vec2::new(window_width, window_height)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, -1.0),
            ..default()
        });

        // Load or create textures first so we can use them for walls
        let textures =
            crate::assets::GameTextures::load_or_create_defaults(&asset_server, &mut images);

        // Walls with textures
        // Left wall
        commands.spawn(WallBundle {
            wall: Wall::Left,
            sprite: SpriteBundle {
                texture: textures.walls.vertical.clone(),
                sprite: Sprite {
                    custom_size: Some(Vec2::new(WALL_THICKNESS, window_height)),
                    ..default()
                },
                transform: Transform::from_xyz(
                    -window_width / 2.0 + WALL_THICKNESS / 2.0,
                    0.0,
                    0.0,
                ),
                ..default()
            },
            collider: Collider {
                size: Vec2::new(WALL_THICKNESS, window_height),
            },
        });

        // Right wall
        commands.spawn(WallBundle {
            wall: Wall::Right,
            sprite: SpriteBundle {
                texture: textures.walls.vertical.clone(),
                sprite: Sprite {
                    custom_size: Some(Vec2::new(WALL_THICKNESS, window_height)),
                    ..default()
                },
                transform: Transform::from_xyz(window_width / 2.0 - WALL_THICKNESS / 2.0, 0.0, 0.0),
                ..default()
            },
            collider: Collider {
                size: Vec2::new(WALL_THICKNESS, window_height),
            },
        });

        // Top wall (positioned below the 50px header)
        commands.spawn(WallBundle {
            wall: Wall::Top,
            sprite: SpriteBundle {
                texture: textures.walls.horizontal.clone(),
                sprite: Sprite {
                    custom_size: Some(Vec2::new(window_width, WALL_THICKNESS)),
                    ..default()
                },
                transform: Transform::from_xyz(
                    0.0,
                    window_height / 2.0 - 50.0 - WALL_THICKNESS / 2.0,
                    0.0,
                ),
                ..default()
            },
            collider: Collider {
                size: Vec2::new(window_width, WALL_THICKNESS),
            },
        });

        // Use background texture if available
        if let Some(bg_handle) = &textures.background {
            commands.spawn(SpriteBundle {
                texture: bg_handle.clone(),
                transform: Transform::from_xyz(0.0, 0.0, -2.0),
                ..default()
            });
        }

        // Paddle with texture
        commands.spawn((
            Paddle::default(),
            SpriteBundle {
                texture: textures.paddle.clone(),
                sprite: Sprite {
                    custom_size: Some(PADDLE_SIZE),
                    ..default()
                },
                transform: Transform::from_xyz(0.0, -window_height / 2.0 + 50.0, 0.0),
                ..default()
            },
            Collider { size: PADDLE_SIZE },
        ));

        // Ball with texture
        commands.spawn((
            Ball::default(),
            SpriteBundle {
                texture: textures.ball.clone(),
                sprite: Sprite {
                    custom_size: Some(Vec2::new(BALL_SIZE, BALL_SIZE)),
                    ..default()
                },
                transform: Transform::from_xyz(0.0, -window_height / 2.0 + 80.0, 1.0),
                ..default()
            },
        ));

        // Store textures as resource for later use
        commands.insert_resource(textures);

        // UI
        spawn_ui(&mut commands);
    }
}

/// Spawn the brick layout based on level
pub fn spawn_bricks_for_level(
    commands: &mut Commands,
    textures: &crate::assets::GameTextures,
    level: u32,
) {
    match level {
        1 => {
            // Level 1: Simple pyramid pattern (15 bricks)
            let spacing = BRICK_SIZE.x + GAP_BETWEEN_BRICKS;
            let y_spacing = BRICK_SIZE.y + GAP_BETWEEN_BRICKS;
            let base_y = 200.0;

            // Row 1: 5 red bricks
            for i in 0..5 {
                let x = (i as f32 - 2.0) * spacing;
                commands.spawn((
                    Brick {
                        health: 1,
                        _max_health: 1,
                        points: 10,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(BrickType::Red),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(x, base_y, 0.0),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }

            // Row 2: 3 orange bricks
            for i in 0..3 {
                let x = (i as f32 - 1.0) * spacing;
                commands.spawn((
                    Brick {
                        health: 2,
                        _max_health: 2,
                        points: 20,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(BrickType::Orange),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(x, base_y + y_spacing, 0.0),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }

            // Row 3: 1 yellow brick at top
            commands.spawn((
                Brick {
                    health: 3,
                    _max_health: 3,
                    points: 30,
                },
                SpriteBundle {
                    texture: textures.get_brick_texture(BrickType::Yellow),
                    sprite: Sprite {
                        custom_size: Some(BRICK_SIZE),
                        ..default()
                    },
                    transform: Transform::from_xyz(0.0, base_y + 2.0 * y_spacing, 0.0),
                    ..default()
                },
                Collider { size: BRICK_SIZE },
            ));
        }
        2 => {
            // Level 2: Diamond pattern (24 bricks)
            let spacing = BRICK_SIZE.x + GAP_BETWEEN_BRICKS;
            let y_spacing = BRICK_SIZE.y + GAP_BETWEEN_BRICKS;
            let base_y = 180.0; // Lowered to stay below header

            // Diamond shape with mixed colors
            let diamond_pattern = [
                (0.0, 3.0, BrickType::Green, 4),    // Top
                (-1.0, 2.0, BrickType::Yellow, 3),  // Upper left
                (1.0, 2.0, BrickType::Yellow, 3),   // Upper right
                (-2.0, 1.0, BrickType::Orange, 2),  // Mid left
                (0.0, 1.0, BrickType::Orange, 2),   // Mid center
                (2.0, 1.0, BrickType::Orange, 2),   // Mid right
                (-3.0, 0.0, BrickType::Red, 1),     // Lower left
                (-1.0, 0.0, BrickType::Red, 1),     // Lower center-left
                (1.0, 0.0, BrickType::Red, 1),      // Lower center-right
                (3.0, 0.0, BrickType::Red, 1),      // Lower right
                (-2.0, -1.0, BrickType::Orange, 2), // Bottom left
                (0.0, -1.0, BrickType::Orange, 2),  // Bottom center
                (2.0, -1.0, BrickType::Orange, 2),  // Bottom right
                (-1.0, -2.0, BrickType::Yellow, 3), // Lower left
                (1.0, -2.0, BrickType::Yellow, 3),  // Lower right
                (0.0, -3.0, BrickType::Green, 4),   // Bottom
            ];

            for (x_mult, y_mult, brick_type, health) in diamond_pattern.iter() {
                commands.spawn((
                    Brick {
                        health: *health,
                        _max_health: *health,
                        points: (*health * 10) as u32,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(*brick_type),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(
                            x_mult * spacing,
                            base_y + y_mult * y_spacing,
                            0.0,
                        ),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }
        }
        3 => {
            // Level 3: Cross pattern (32 bricks)
            let spacing = BRICK_SIZE.x + GAP_BETWEEN_BRICKS;
            let y_spacing = BRICK_SIZE.y + GAP_BETWEEN_BRICKS;
            let base_y = 200.0;

            // Horizontal bar: 7 bricks
            for i in -3i32..=3 {
                let health = if i.abs() <= 1 { 3 } else { 2 };
                let brick_type = BrickType::from_health(health);
                commands.spawn((
                    Brick {
                        health,
                        _max_health: health,
                        points: (health * 10) as u32,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(brick_type),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(i as f32 * spacing, base_y, 0.0),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }

            // Vertical bar: 5 bricks (excluding center)
            for j in -2i32..=2 {
                if j == 0 {
                    continue;
                } // Skip center (already placed)
                let health = if j.abs() == 1 { 4 } else { 2 };
                let brick_type = BrickType::from_health(health);
                commands.spawn((
                    Brick {
                        health,
                        _max_health: health,
                        points: (health * 10) as u32,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(brick_type),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(0.0, base_y + j as f32 * y_spacing, 0.0),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }

            // Add corner decorations
            for (x, y) in [(2, 2), (-2, 2), (2, -2), (-2, -2)].iter() {
                commands.spawn((
                    Brick {
                        health: 5,
                        _max_health: 5,
                        points: 50,
                    },
                    SpriteBundle {
                        texture: textures.get_brick_texture(BrickType::Blue),
                        sprite: Sprite {
                            custom_size: Some(BRICK_SIZE),
                            ..default()
                        },
                        transform: Transform::from_xyz(
                            *x as f32 * spacing,
                            base_y + *y as f32 * y_spacing,
                            0.0,
                        ),
                        ..default()
                    },
                    Collider { size: BRICK_SIZE },
                ));
            }
        }
        4 => {
            // Level 4: Checkerboard pattern (40 bricks)
            let spacing = BRICK_SIZE.x + GAP_BETWEEN_BRICKS;
            let y_spacing = BRICK_SIZE.y + GAP_BETWEEN_BRICKS;
            let base_y = 200.0; // Lowered to stay below header

            for row in 0..5 {
                for col in 0..8 {
                    // Checkerboard: skip every other brick
                    if (row + col) % 2 == 0 {
                        let health = match row {
                            0 => 5, // Top row: blue
                            1 => 4, // Green
                            2 => 3, // Yellow
                            3 => 2, // Orange
                            _ => 1, // Bottom: red
                        };
                        let brick_type = BrickType::from_health(health);

                        let x = (col as f32 - 3.5) * spacing;
                        let y = base_y - row as f32 * y_spacing;

                        commands.spawn((
                            Brick {
                                health,
                                _max_health: health,
                                points: (health * 10) as u32,
                            },
                            SpriteBundle {
                                texture: textures.get_brick_texture(brick_type),
                                sprite: Sprite {
                                    custom_size: Some(BRICK_SIZE),
                                    ..default()
                                },
                                transform: Transform::from_xyz(x, y, 0.0),
                                ..default()
                            },
                            Collider { size: BRICK_SIZE },
                        ));
                    }
                }
            }
        }
        _ => {
            // Level 5+: Full original grid (60 bricks)
            let total_width =
                BRICK_COLUMNS as f32 * (BRICK_SIZE.x + GAP_BETWEEN_BRICKS) - GAP_BETWEEN_BRICKS;
            let start_x = -total_width / 2.0 + BRICK_SIZE.x / 2.0;
            let start_y = 200.0; // Lowered to stay below header

            for row in 0..BRICK_ROWS {
                for column in 0..BRICK_COLUMNS {
                    let brick_x = start_x + column as f32 * (BRICK_SIZE.x + GAP_BETWEEN_BRICKS);
                    let brick_y = start_y - row as f32 * (BRICK_SIZE.y + GAP_BETWEEN_BRICKS);

                    // Classic pattern: health decreases with each row
                    let health = ((BRICK_ROWS - row) as i32).min(6);
                    let points = (health * 10) as u32;

                    let brick_type = BrickType::from_health(health);

                    commands.spawn((
                        Brick {
                            health,
                            _max_health: health,
                            points,
                        },
                        SpriteBundle {
                            texture: textures.get_brick_texture(brick_type),
                            sprite: Sprite {
                                custom_size: Some(BRICK_SIZE),
                                ..default()
                            },
                            transform: Transform::from_xyz(brick_x, brick_y, 0.0),
                            ..default()
                        },
                        Collider { size: BRICK_SIZE },
                    ));
                }
            }
        }
    }
}

/// Spawn UI elements with better visibility
fn spawn_ui(commands: &mut Commands) {
    // Top header bar background
    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Px(50.0),
            top: Val::Px(0.0),
            ..default()
        },
        background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
        ..default()
    });

    // UI Container for score (left side)
    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                top: Val::Px(10.0),
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                ScoreboardUi,
                TextBundle::from_section(
                    "Score: 0",
                    TextStyle {
                        font_size: 30.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ),
            ));
        });

    // UI Container for level (center)
    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Percent(45.0), // Adjusted to center better
                top: Val::Px(10.0),
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                LevelUi,
                TextBundle::from_section(
                    "Level: 1",
                    TextStyle {
                        font_size: 30.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ),
            ));
        });

    // UI Container for lives (right side - will be hearts)
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(20.0),
                    top: Val::Px(10.0),
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
                ..default()
            },
            LivesUi,
        ))
        .with_children(|parent| {
            // Initially spawn 3 hearts (will be updated by update_ui_system)
            for _ in 0..3 {
                parent.spawn(NodeBundle {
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

/// Setup menu screen
pub fn setup_menu_system(mut commands: Commands) {
    // Menu UI with dark background panel
    commands.spawn((
        NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ..default()
        },
        MenuUi,
    ))
    .with_children(|parent| {
        parent.spawn(NodeBundle {
            style: Style {
                padding: UiRect::all(Val::Px(30.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            ..default()
        })
        .with_children(|inner| {
            inner.spawn(
                TextBundle::from_section(
                    "BREAKOUT\n\nPress SPACE to Start\n\nControls:\nLeft/Right Arrow Keys or A/D - Move Paddle\nSPACE - Launch Ball\nP - Pause\nESC - Quit",
                    TextStyle {
                        font_size: 40.0,
                        color: Color::WHITE,
                        ..default()
                    },
                )
                .with_text_justify(JustifyText::Center),
            );
        });
    });
}

/// Setup game over screen
pub fn setup_game_over_system(mut commands: Commands, game_state: Res<GameState>) {
    commands.spawn((
        NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ..default()
        },
        GameOverUi,
    ))
    .with_children(|parent| {
        parent.spawn(NodeBundle {
            style: Style {
                padding: UiRect::all(Val::Px(30.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            ..default()
        })
        .with_children(|inner| {
            inner.spawn(
                TextBundle::from_section(
                    format!("GAME OVER\n\nFinal Score: {}\n\nPress R to Restart\nPress ESC to Quit", game_state.score),
                    TextStyle {
                        font_size: 40.0,
                        color: Color::srgb(1.0, 0.5, 0.5),
                        ..default()
                    },
                )
                .with_text_justify(JustifyText::Center),
            );
        });
    });
}

/// Setup victory screen
pub fn setup_victory_system(mut commands: Commands, game_state: Res<GameState>) {
    commands.spawn((
        NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ..default()
        },
        VictoryUi,
    ))
    .with_children(|parent| {
        parent.spawn(NodeBundle {
            style: Style {
                padding: UiRect::all(Val::Px(30.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            ..default()
        })
        .with_children(|inner| {
            inner.spawn(
                TextBundle::from_section(
                    format!("VICTORY!\n\nYou completed Level {}!\nFinal Score: {}\n\nPress R to Play Again\nPress ESC to Quit", game_state.level, game_state.score),
                    TextStyle {
                        font_size: 40.0,
                        color: Color::srgb(0.5, 1.0, 0.5),
                        ..default()
                    },
                )
                .with_text_justify(JustifyText::Center),
            );
        });
    });
}
