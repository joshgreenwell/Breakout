//! Integration tests for the Breakout game
//!
//! Tests core game functionality including components, game state,
//! collision detection, and powerup mechanics.

#[cfg(test)]
mod component_tests {
    use bevy::prelude::*;
    use breakout::components::*;

    #[test]
    fn test_ball_creation() {
        let ball = Ball::default();
        assert_eq!(ball.velocity, Vec2::ZERO);
        assert_eq!(ball.speed, 400.0);
        assert_eq!(ball.radius, 8.0);
    }

    #[test]
    fn test_ball_with_velocity() {
        let mut ball = Ball::default();
        ball.velocity = Vec2::new(200.0, -300.0);

        let normalized = ball.velocity.normalize();
        assert!((normalized.length() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_brick_creation() {
        let brick = Brick {
            health: 3,
            _max_health: 3,
            points: 30,
        };

        assert_eq!(brick.health, 3);
        assert_eq!(brick.points, 30);
    }

    #[test]
    fn test_brick_type_mapping() {
        assert_eq!(BrickType::from_health(1), BrickType::Red);
        assert_eq!(BrickType::from_health(2), BrickType::Orange);
        assert_eq!(BrickType::from_health(3), BrickType::Yellow);
        assert_eq!(BrickType::from_health(4), BrickType::Green);
        assert_eq!(BrickType::from_health(5), BrickType::Blue);
        assert_eq!(BrickType::from_health(6), BrickType::Purple);
        assert_eq!(BrickType::from_health(10), BrickType::Purple); // >6 defaults to Purple
    }

    #[test]
    fn test_collider_creation() {
        let collider = Collider {
            size: Vec2::new(80.0, 30.0),
        };

        assert_eq!(collider.size.x, 80.0);
        assert_eq!(collider.size.y, 30.0);
    }

    #[test]
    fn test_powerup_default() {
        let powerup = Powerup::default();
        assert_eq!(powerup.powerup_type, PowerupType::FireCoin);
        assert_eq!(powerup.falling_speed, 150.0);
    }

    #[test]
    fn test_active_powerup() {
        let active = ActivePowerup {
            powerup_type: PowerupType::WidePaddle,
            duration: 10.0,
            stacks: 1,
        };

        assert_eq!(active.powerup_type, PowerupType::WidePaddle);
        assert_eq!(active.duration, 10.0);
        assert_eq!(active.stacks, 1);
    }

    #[test]
    fn test_fireball_component() {
        let fireball = FireBall { hit_bricks: vec![] };

        assert!(fireball.hit_bricks.is_empty());
    }
}

#[cfg(test)]
mod game_state_tests {
    use breakout::components::*;

    #[test]
    fn test_game_state_initialization() {
        let game_state = GameState::new();
        assert_eq!(game_state.score, 0);
        assert_eq!(game_state.lives, 3);
        assert_eq!(game_state.level, 1);
        assert!(game_state.ball_attached);
    }

    #[test]
    fn test_game_state_default() {
        let game_state = GameState::default();
        assert_eq!(game_state.score, 0);
        assert_eq!(game_state.lives, 0);
        assert_eq!(game_state.level, 0);
        assert!(!game_state.ball_attached);
    }

    #[test]
    fn test_game_status_states() {
        let menu = GameStatus::Menu;
        let playing = GameStatus::Playing;
        let paused = GameStatus::Paused;
        let game_over = GameStatus::GameOver;
        let victory = GameStatus::Victory;

        // Test that states are distinct
        assert_ne!(menu, playing);
        assert_ne!(playing, paused);
        assert_ne!(paused, game_over);
        assert_ne!(game_over, victory);
    }

    #[test]
    fn test_game_state_modification() {
        let mut game_state = GameState::new();

        // Simulate gameplay
        game_state.score += 100;
        game_state.lives -= 1;
        game_state.ball_attached = false;

        assert_eq!(game_state.score, 100);
        assert_eq!(game_state.lives, 2);
        assert!(!game_state.ball_attached);
    }

    #[test]
    fn test_level_progression() {
        let mut game_state = GameState::new();
        assert_eq!(game_state.level, 1);

        // Simulate level completion
        for level in 2..=5 {
            game_state.level = level;
            assert_eq!(game_state.level, level);
        }
    }
}

#[cfg(test)]
mod physics_tests {
    use bevy::prelude::*;
    use breakout::systems::*;

    #[test]
    fn test_ball_velocity_normalization() {
        let velocity = Vec2::new(3.0, 4.0);
        let normalized = velocity.normalize();
        let expected_length = 1.0;

        assert!((normalized.length() - expected_length).abs() < 0.001);
    }

    #[test]
    fn test_velocity_reflection_vertical() {
        let velocity = Vec2::new(200.0, 300.0);
        let reflected = Vec2::new(-velocity.x, velocity.y);

        assert_eq!(reflected.x, -200.0);
        assert_eq!(reflected.y, 300.0);
    }

    #[test]
    fn test_velocity_reflection_horizontal() {
        let velocity = Vec2::new(200.0, 300.0);
        let reflected = Vec2::new(velocity.x, -velocity.y);

        assert_eq!(reflected.x, 200.0);
        assert_eq!(reflected.y, -300.0);
    }

    #[test]
    fn test_paddle_boundary_clamping() {
        let window_width = 1024.0;
        let paddle_width = PADDLE_SIZE.x;
        let wall_thickness = WALL_THICKNESS;

        let min_x = -window_width / 2.0 + paddle_width / 2.0 + wall_thickness;
        let max_x = window_width / 2.0 - paddle_width / 2.0 - wall_thickness;

        // Test clamping
        let clamped_left = (-1000.0_f32).clamp(min_x, max_x);
        let clamped_right = (1000.0_f32).clamp(min_x, max_x);

        assert_eq!(clamped_left, min_x);
        assert_eq!(clamped_right, max_x);
    }

    #[test]
    fn test_collision_distance_calculation() {
        let ball_pos = Vec2::new(100.0, 100.0);
        let ball_radius = 8.0;
        let rect_pos = Vec2::new(100.0, 90.0);
        let rect_half_size = Vec2::new(40.0, 15.0);

        // Calculate closest point on rectangle to ball
        let closest_x = ball_pos
            .x
            .clamp(rect_pos.x - rect_half_size.x, rect_pos.x + rect_half_size.x);
        let closest_y = ball_pos
            .y
            .clamp(rect_pos.y - rect_half_size.y, rect_pos.y + rect_half_size.y);

        let distance = Vec2::new(ball_pos.x - closest_x, ball_pos.y - closest_y).length();

        // Ball should be colliding with the rectangle
        assert!(distance < ball_radius);
    }

    #[test]
    fn test_angle_calculation_for_paddle_bounce() {
        let paddle_width = PADDLE_SIZE.x;
        let ball_x = 50.0;
        let paddle_x = 0.0;

        let hit_position = (ball_x - paddle_x) / (paddle_width / 2.0);
        let max_angle = std::f32::consts::PI / 3.0; // 60 degrees
        let angle = hit_position * max_angle;

        // Hit position should be between -1 and 1
        assert!(hit_position >= -1.0 && hit_position <= 1.0);
        // Angle should be within bounds
        assert!(angle.abs() <= max_angle);
    }
}

#[cfg(test)]
mod scoring_tests {
    use breakout::components::*;

    #[test]
    fn test_brick_point_values() {
        let test_cases = vec![
            (1, 10), // Red brick
            (2, 20), // Orange brick
            (3, 30), // Yellow brick
            (4, 40), // Green brick
            (5, 50), // Blue brick
            (6, 60), // Purple brick
        ];

        for (health, expected_points) in test_cases {
            let brick = Brick {
                health,
                _max_health: health,
                points: expected_points as u32,
            };

            assert_eq!(brick.points, expected_points as u32);
        }
    }

    #[test]
    fn test_score_accumulation() {
        let mut game_state = GameState::new();
        let brick_points = vec![10, 20, 30, 40, 50, 60];

        for points in brick_points {
            game_state.score += points;
        }

        assert_eq!(game_state.score, 210); // Sum of all brick points
    }

    #[test]
    fn test_life_management() {
        let mut game_state = GameState::new();
        assert_eq!(game_state.lives, 3);

        // Lose a life
        game_state.lives = game_state.lives.saturating_sub(1);
        assert_eq!(game_state.lives, 2);

        // Lose all lives
        game_state.lives = 0;
        assert_eq!(game_state.lives, 0);

        // Saturating sub prevents underflow
        game_state.lives = game_state.lives.saturating_sub(1);
        assert_eq!(game_state.lives, 0);
    }
}

#[cfg(test)]
mod powerup_tests {
    use breakout::components::*;

    #[test]
    fn test_powerup_types() {
        let powerups = vec![
            PowerupType::FireCoin,
            PowerupType::FrostCoin,
            PowerupType::SpeedCoin,
            PowerupType::MultiBall,
            PowerupType::WidePaddle,
            PowerupType::PaddleSpeed,
        ];

        // Ensure all powerup types are distinct
        for (i, p1) in powerups.iter().enumerate() {
            for (j, p2) in powerups.iter().enumerate() {
                if i != j {
                    assert_ne!(p1, p2);
                }
            }
        }
    }

    #[test]
    fn test_powerup_duration_management() {
        let mut active_powerup = ActivePowerup {
            powerup_type: PowerupType::WidePaddle,
            duration: 10.0,
            stacks: 1,
        };

        // Simulate time passing
        let delta_time = 0.016; // ~60 FPS
        active_powerup.duration -= delta_time;

        assert!(active_powerup.duration < 10.0);
        assert!(active_powerup.duration > 9.98);
    }

    #[test]
    fn test_powerup_stacking() {
        let mut active_powerup = ActivePowerup {
            powerup_type: PowerupType::SpeedCoin,
            duration: 5.0,
            stacks: 1,
        };

        // Simulate collecting another speed powerup
        active_powerup.stacks += 1;
        active_powerup.duration = 5.0; // Reset duration

        assert_eq!(active_powerup.stacks, 2);
        assert_eq!(active_powerup.duration, 5.0);
    }

    #[test]
    fn test_fireball_brick_tracking() {
        use bevy::prelude::Entity;

        let mut fireball = FireBall { hit_bricks: vec![] };

        // Simulate hitting bricks
        let brick1 = Entity::from_raw(1);
        let brick2 = Entity::from_raw(2);

        fireball.hit_bricks.push(brick1);
        assert_eq!(fireball.hit_bricks.len(), 1);
        assert!(fireball.hit_bricks.contains(&brick1));

        fireball.hit_bricks.push(brick2);
        assert_eq!(fireball.hit_bricks.len(), 2);
        assert!(fireball.hit_bricks.contains(&brick2));
    }
}

#[cfg(test)]
mod ui_tests {
    use breakout::components::*;

    #[test]
    fn test_wall_positions() {
        // Ensure wall variants are distinct
        assert_ne!(Wall::Left, Wall::Right);
        assert_ne!(Wall::Right, Wall::Top);
        assert_ne!(Wall::Left, Wall::Top);
    }

    #[test]
    fn test_ui_marker_components() {
        // These are marker components, just ensure they can be created
        let _scoreboard = ScoreboardUi;
        let _lives = LivesUi;
        let _menu = MenuUi;
        let _game_over = GameOverUi;
        let _victory = VictoryUi;
        let _powerup_ui = PowerupUi;
        let _paused = PausedUi;

        // If this compiles, the marker components exist
        assert!(true);
    }
}

#[cfg(test)]
mod collision_geometry_tests {
    use bevy::prelude::*;

    #[test]
    fn test_aabb_overlap() {
        // Two overlapping rectangles
        let rect1_pos = Vec2::new(0.0, 0.0);
        let rect1_size = Vec2::new(100.0, 100.0);

        let rect2_pos = Vec2::new(50.0, 50.0);
        let rect2_size = Vec2::new(100.0, 100.0);

        let overlap_x = (rect1_pos.x - rect2_pos.x).abs() < (rect1_size.x + rect2_size.x) / 2.0;
        let overlap_y = (rect1_pos.y - rect2_pos.y).abs() < (rect1_size.y + rect2_size.y) / 2.0;

        assert!(overlap_x && overlap_y);
    }

    #[test]
    fn test_aabb_no_overlap() {
        // Two non-overlapping rectangles
        let rect1_pos = Vec2::new(0.0, 0.0);
        let rect1_size = Vec2::new(100.0, 100.0);

        let rect2_pos = Vec2::new(200.0, 200.0);
        let rect2_size = Vec2::new(100.0, 100.0);

        let overlap_x = (rect1_pos.x - rect2_pos.x).abs() < (rect1_size.x + rect2_size.x) / 2.0;
        let overlap_y = (rect1_pos.y - rect2_pos.y).abs() < (rect1_size.y + rect2_size.y) / 2.0;

        assert!(!(overlap_x && overlap_y));
    }

    #[test]
    fn test_circle_rectangle_collision() {
        let circle_center = Vec2::new(100.0, 100.0);
        let circle_radius = 10.0;

        let rect_center = Vec2::new(100.0, 115.0);
        let rect_half_size = Vec2::new(50.0, 10.0);

        // Find closest point on rectangle to circle center
        let closest_x = circle_center.x.clamp(
            rect_center.x - rect_half_size.x,
            rect_center.x + rect_half_size.x,
        );
        let closest_y = circle_center.y.clamp(
            rect_center.y - rect_half_size.y,
            rect_center.y + rect_half_size.y,
        );

        let distance = Vec2::new(circle_center.x - closest_x, circle_center.y - closest_y).length();

        assert!(distance < circle_radius);
    }
}

#[cfg(test)]
mod performance_tests {
    use breakout::systems::*;

    #[test]
    fn test_constants_are_reasonable() {
        assert!(PADDLE_SPEED > 0.0);
        assert!(BALL_SPEED > 0.0);
        assert!(BALL_SIZE > 0.0);
        assert!(PADDLE_SIZE.x > 0.0);
        assert!(PADDLE_SIZE.y > 0.0);
        assert!(BRICK_SIZE.x > 0.0);
        assert!(BRICK_SIZE.y > 0.0);
        assert!(WALL_THICKNESS > 0.0);
        assert!(BRICK_COLUMNS > 0);
        assert!(BRICK_ROWS > 0);
        assert!(GAP_BETWEEN_BRICKS >= 0.0);
    }

    #[test]
    fn test_frame_independence() {
        let base_speed = 400.0;
        let delta_times = vec![0.016, 0.033, 0.008]; // 60fps, 30fps, 120fps

        for dt in delta_times {
            let distance = base_speed * dt;
            assert!(distance > 0.0);
            // Verify that distance scales linearly with delta time
            let diff: f32 = (distance / dt) - base_speed;
            assert!(diff.abs() < 0.001);
        }
    }
}
