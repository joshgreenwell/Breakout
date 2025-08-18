//! Audio control systems for toggling music and sound effects

use crate::audio::{AudioSettings, BackgroundMusic};
use crate::components::GameStatus;
use bevy::prelude::*;

/// Handle audio toggle inputs during pause
pub fn handle_audio_toggles_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut audio_settings: ResMut<AudioSettings>,
    state: Res<State<GameStatus>>,
    mut commands: Commands,
    music_query: Query<Entity, With<BackgroundMusic>>,
    paused_query: Query<Entity, With<crate::components::PausedUi>>,
) {
    // Only handle audio toggles when paused
    if *state.get() != GameStatus::Paused {
        return;
    }

    // Toggle music
    if keyboard_input.just_pressed(KeyCode::KeyM) {
        audio_settings.music_enabled = !audio_settings.music_enabled;

        // Stop music immediately if disabled
        if !audio_settings.music_enabled {
            for entity in music_query.iter() {
                commands.entity(entity).despawn();
            }
        }

        // Refresh pause menu to show updated status
        refresh_pause_menu(&mut commands, &paused_query, &audio_settings);
    }

    // Toggle sound effects
    if keyboard_input.just_pressed(KeyCode::KeyS) {
        audio_settings.sfx_enabled = !audio_settings.sfx_enabled;

        // Refresh pause menu to show updated status
        refresh_pause_menu(&mut commands, &paused_query, &audio_settings);
    }
}

/// Refresh the pause menu to show updated audio settings
fn refresh_pause_menu(
    commands: &mut Commands,
    paused_query: &Query<Entity, With<crate::components::PausedUi>>,
    audio_settings: &AudioSettings,
) {
    // Remove existing pause menu
    for entity in paused_query.iter() {
        commands.entity(entity).despawn_recursive();
    }

    // Recreate pause menu with updated settings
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
            crate::components::PausedUi,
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

                    // Sound Options with current status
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
