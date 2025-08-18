//! Performance profiling and diagnostics for the Breakout game
//!
//! This module provides real-time performance monitoring and profiling tools.
//!
//! # Usage
//!
//! The profiling system is automatically enabled when the `ProfilingPlugin` is added.
//! Use the following keyboard shortcuts during gameplay:
//!
//! - **F3** - Toggle FPS display
//! - **F4** - Toggle detailed performance statistics
//!
//! # Example
//!
//! ```rust,no_run
//! # use bevy::prelude::*;
//! # use breakout::profiling::ProfilingPlugin;
//! # let mut app = App::new();
//! app.add_plugins(ProfilingPlugin);
//! ```

use bevy::diagnostic::{
    DiagnosticsStore, EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin,
    SystemInformationDiagnosticsPlugin,
};
use bevy::prelude::*;

/// Plugin for performance profiling
pub struct ProfilingPlugin;

impl Plugin for ProfilingPlugin {
    fn build(&self, app: &mut App) {
        app
            // Add diagnostic plugins
            .add_plugins((
                FrameTimeDiagnosticsPlugin,
                EntityCountDiagnosticsPlugin,
                SystemInformationDiagnosticsPlugin,
            ))
            // Add our custom profiling systems
            .add_systems(Startup, setup_fps_counter)
            .add_systems(Update, (update_fps_text, toggle_profiling_display));
    }
}

/// Component for FPS display text
#[derive(Component)]
pub struct FpsText;

/// Component for the profiling overlay
#[derive(Component)]
pub struct ProfilingOverlay;

/// Resource to track profiling display state
#[derive(Resource)]
pub struct ProfilingState {
    pub show_fps: bool,
    pub show_detailed: bool,
}

impl Default for ProfilingState {
    fn default() -> Self {
        Self {
            show_fps: true,       // Show FPS by default
            show_detailed: false, // Hide detailed stats by default
        }
    }
}

/// Setup FPS counter UI
fn setup_fps_counter(mut commands: Commands) {
    // Initialize profiling state
    commands.insert_resource(ProfilingState::default());

    // Create FPS counter in top-left corner
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10.0),
                    bottom: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(5.0)),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
                ..default()
            },
            ProfilingOverlay,
        ))
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_sections([
                    TextSection::new(
                        "FPS: ",
                        TextStyle {
                            font_size: 20.0,
                            color: Color::srgb(0.0, 1.0, 0.0),
                            ..default()
                        },
                    ),
                    TextSection::new(
                        "0.00",
                        TextStyle {
                            font_size: 20.0,
                            color: Color::srgb(0.0, 1.0, 0.0),
                            ..default()
                        },
                    ),
                    TextSection::new(
                        "\n",
                        TextStyle {
                            font_size: 20.0,
                            color: Color::WHITE,
                            ..default()
                        },
                    ),
                    // Detailed stats sections (initially empty)
                    TextSection::new(
                        "",
                        TextStyle {
                            font_size: 16.0,
                            color: Color::srgb(0.8, 0.8, 0.8),
                            ..default()
                        },
                    ),
                ]),
                FpsText,
            ));
        });
}

/// Update FPS display
fn update_fps_text(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut Text, With<FpsText>>,
    mut overlay_query: Query<&mut Visibility, With<ProfilingOverlay>>,
    profiling_state: Res<ProfilingState>,
) {
    // Toggle overlay visibility
    if let Ok(mut visibility) = overlay_query.get_single_mut() {
        *visibility = if profiling_state.show_fps {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    // Update FPS text
    for mut text in &mut query {
        // Update FPS
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
            if let Some(value) = fps.smoothed() {
                text.sections[1].value = format!("{value:.2}");

                // Color code FPS
                text.sections[1].style.color = if value >= 60.0 {
                    Color::srgb(0.0, 1.0, 0.0) // Green for good FPS
                } else if value >= 30.0 {
                    Color::srgb(1.0, 1.0, 0.0) // Yellow for okay FPS
                } else {
                    Color::srgb(1.0, 0.0, 0.0) // Red for poor FPS
                };
            }
        }

        // Update detailed stats if enabled
        if profiling_state.show_detailed {
            let mut detailed_text = String::new();

            // Frame time
            if let Some(frame_time) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FRAME_TIME) {
                if let Some(value) = frame_time.smoothed() {
                    detailed_text.push_str(&format!("Frame Time: {value:.2}ms\n"));
                }
            }

            // Entity count
            if let Some(entity_count) = diagnostics.get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
            {
                if let Some(value) = entity_count.smoothed() {
                    detailed_text.push_str(&format!("Entities: {value:.0}\n"));
                }
            }

            // Add profiling help text
            detailed_text.push_str("\n[F3] Toggle FPS\n[F4] Toggle Details");

            text.sections[3].value = detailed_text;
        } else {
            text.sections[3].value = String::new();
        }
    }
}

/// Toggle profiling display with keyboard shortcuts
fn toggle_profiling_display(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut profiling_state: ResMut<ProfilingState>,
) {
    // F3 to toggle FPS display
    if keyboard_input.just_pressed(KeyCode::F3) {
        profiling_state.show_fps = !profiling_state.show_fps;
        info!(
            "FPS display: {}",
            if profiling_state.show_fps {
                "ON"
            } else {
                "OFF"
            }
        );
    }

    // F4 to toggle detailed profiling
    if keyboard_input.just_pressed(KeyCode::F4) {
        profiling_state.show_detailed = !profiling_state.show_detailed;
        info!(
            "Detailed profiling: {}",
            if profiling_state.show_detailed {
                "ON"
            } else {
                "OFF"
            }
        );
    }
}

/// System to log performance warnings
pub fn performance_warning_system(
    diagnostics: Res<DiagnosticsStore>,
    mut last_warning: Local<Option<std::time::Instant>>,
) {
    // Only check every 5 seconds to avoid spam
    let now = std::time::Instant::now();
    if let Some(last) = *last_warning {
        if now.duration_since(last).as_secs() < 5 {
            return;
        }
    }

    // Check FPS and warn if too low
    if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
        if let Some(value) = fps.smoothed() {
            if value < 30.0 {
                warn!("Low FPS detected: {:.2}", value);
                *last_warning = Some(now);
            }
        }
    }

    // Check entity count and warn if too high
    if let Some(entity_count) = diagnostics.get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT) {
        if let Some(value) = entity_count.smoothed() {
            if value > 1000.0 {
                warn!("High entity count: {:.0}", value);
                *last_warning = Some(now);
            }
        }
    }
}
