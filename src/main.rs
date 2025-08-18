//! Breakout - A classic arcade game implementation using Bevy

// Hide console window on Windows
#![windows_subsystem = "windows"]

mod assets;
mod audio;
mod audio_controls;
mod components;
mod powerups;
mod setup;
mod systems;
// mod audio_diagnostic;  // Removed audio diagnostic UI
#[cfg(debug_assertions)]
mod dev_console;
#[cfg(debug_assertions)]
mod profiling;

use bevy::prelude::*;
use components::*;
use setup::*;
use systems::*;

const WINDOW_WIDTH: f32 = 1024.0;
const WINDOW_HEIGHT: f32 = 768.0;

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Breakout in Rust".to_string(),
                    resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                    resizable: false,
                    ..default()
                }),
                ..default()
            })
            .set(bevy::log::LogPlugin {
                level: bevy::log::Level::INFO,
                filter: "breakout=info,bevy_render=warn,bevy_ecs=warn,wgpu=error".into(),
                ..default()
            }),
    );

    // Only add profiling plugin in debug builds
    #[cfg(debug_assertions)]
    app.add_plugins(profiling::ProfilingPlugin);

    app.init_state::<GameStatus>()
        .init_resource::<GameState>()
        .init_resource::<audio::AudioSettings>()
        // .init_resource::<audio_diagnostic::AudioDiagnosticResults>()  // Removed audio diagnostic
        .add_event::<powerups::BrickDestroyedEvent>()
        .add_event::<audio::SoundEvent>()
        .add_systems(
            Startup,
            (
                assets::load_textures_system,
                audio::load_audio_system,
                setup_system,
                systems::update_ui_system,
            )
                .chain(),
        )
        .add_systems(OnEnter(GameStatus::Menu), setup_menu_system)
        .add_systems(OnEnter(GameStatus::GameOver), setup_game_over_system)
        .add_systems(OnEnter(GameStatus::Victory), setup_victory_system)
        .add_systems(
            Update,
            (
                handle_menu_input.run_if(in_state(GameStatus::Menu)),
                handle_game_over_input.run_if(in_state(GameStatus::GameOver)),
                handle_victory_input.run_if(in_state(GameStatus::Victory)),
            ),
        )
        .add_systems(
            Update,
            (
                paddle_movement_system,
                ball_launch_system,
                ball_attachment_system,
                ball_movement_system,
                ball_wall_collision_system,
                ball_paddle_collision_system,
                ball_brick_collision_system,
                ball_lost_system,
                update_ui_system,
                check_game_status_system,
                pause_system,
                handle_escape_during_gameplay,
            )
                .run_if(in_state(GameStatus::Playing)),
        )
        .add_systems(
            Update,
            (
                // Powerup systems
                powerups::spawn_powerup_system,
                powerups::powerup_movement_system,
                powerups::powerup_collection_system,
                powerups::update_powerup_duration_system,
                powerups::fire_coin_effect_system,
                powerups::frost_coin_effect_system,
                powerups::speed_coin_effect_system,
                powerups::wide_paddle_effect_system,
                powerups::paddle_speed_effect_system,
                powerups::cleanup_powerups_system,
                powerups::update_powerup_ui_system,
            )
                .run_if(in_state(GameStatus::Playing)),
        )
        .add_systems(
            Update,
            (
                pause_system,
                handle_escape_during_gameplay,
                audio_controls::handle_audio_toggles_system,
            )
                .run_if(in_state(GameStatus::Paused)),
        )
        .add_systems(
            Update,
            (
                audio::manage_music_system,
                audio::handle_sound_events_system,
                audio::cleanup_sound_effects_system,
                // audio_diagnostic::test_audio_loading_system,  // Removed audio diagnostic
                // audio_diagnostic::display_diagnostic_results,  // Removed audio diagnostic
                // audio_diagnostic::toggle_diagnostic_display,   // Removed audio diagnostic
            ),
        );

    // Only add dev console and profiling systems in debug builds
    #[cfg(debug_assertions)]
    {
        app.add_systems(
            Startup,
            (
                dev_console::init_dev_console,
                dev_console::setup_dev_help_text,
            ),
        )
        .add_systems(
            Update,
            (
                dev_console::handle_dev_input,
                dev_console::update_dev_console_ui,
                dev_console::apply_invincibility_system,
            )
                .run_if(in_state(GameStatus::Playing)),
        )
        .add_systems(Update, profiling::performance_warning_system);
    }

    app.run();
}

/// Handle menu input
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_menu_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameStatus>>,
    mut game_state: ResMut<GameState>,
    mut commands: Commands,
    // Query for all game entities to respawn them
    game_query: Query<Entity, Or<(With<Ball>, With<Paddle>, With<Brick>)>>,
    menu_query: Query<Entity, With<components::MenuUi>>,
    window: Query<&Window>,
    textures: Option<Res<assets::GameTextures>>,
    mut sound_events: EventWriter<audio::SoundEvent>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        info!("Starting new game from menu");
        sound_events.send(audio::SoundEvent::MenuSelect);
        *game_state = GameState::new();

        // Clear menu UI
        for entity in menu_query.iter() {
            commands.entity(entity).despawn_recursive();
        }

        // Clear existing game entities
        for entity in game_query.iter() {
            commands.entity(entity).despawn();
        }

        // Respawn game entities
        if let Ok(window) = window.get_single() {
            let _window_width = window.width();
            let window_height = window.height();

            // Get textures or use default colors
            let (paddle_texture, ball_texture) = if let Some(ref textures) = textures {
                (textures.paddle.clone(), textures.ball.clone())
            } else {
                // Create default colored textures if GameTextures not available
                (Handle::default(), Handle::default())
            };

            // Respawn paddle
            commands.spawn((
                Paddle::default(),
                SpriteBundle {
                    texture: paddle_texture,
                    sprite: Sprite {
                        custom_size: Some(PADDLE_SIZE),
                        ..default()
                    },
                    transform: Transform::from_xyz(0.0, -window_height / 2.0 + 50.0, 0.0),
                    ..default()
                },
                Collider { size: PADDLE_SIZE },
            ));

            // Respawn ball
            commands.spawn((
                Ball::default(),
                SpriteBundle {
                    texture: ball_texture,
                    sprite: Sprite {
                        custom_size: Some(Vec2::new(BALL_SIZE, BALL_SIZE)),
                        ..default()
                    },
                    transform: Transform::from_xyz(0.0, -window_height / 2.0 + 80.0, 1.0),
                    ..default()
                },
            ));

            // Respawn bricks for level 1
            if let Some(textures) = textures.as_deref() {
                setup::spawn_bricks_for_level(&mut commands, textures, 1);
            }
        }
        next_state.set(GameStatus::Playing);
        info!("Game state changed to Playing");
    } else if keyboard_input.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

/// Handle game over input
fn handle_game_over_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameStatus>>,
    mut commands: Commands,
    ui_query: Query<Entity, With<components::GameOverUi>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyR) {
        // Clean up game over UI
        for entity in ui_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        next_state.set(GameStatus::Menu);
    } else if keyboard_input.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

/// Handle victory input
fn handle_victory_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameStatus>>,
    mut commands: Commands,
    ui_query: Query<Entity, With<components::VictoryUi>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyR) {
        // Clean up victory UI
        for entity in ui_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        next_state.set(GameStatus::Menu);
    } else if keyboard_input.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

/// Handle ESC key during gameplay
fn handle_escape_during_gameplay(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameStatus>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameStatus::Playing | GameStatus::Paused => {
                std::process::exit(0);
            }
            _ => {}
        }
    }
}
