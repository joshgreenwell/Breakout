//! Audio diagnostic tool to validate audio files
//! Run this to check if audio files are in the correct format

use bevy::prelude::*;
use std::path::Path;

/// Component to track diagnostic state
#[derive(Component)]
pub struct AudioDiagnosticUi;

/// Resource to store diagnostic results
#[derive(Resource, Default)]
pub struct AudioDiagnosticResults {
    pub music_files: Vec<(String, bool, String)>, // (filename, loaded_ok, error_msg)
    pub sfx_files: Vec<(String, bool, String)>,
    pub checked: bool,
}

/// System to test loading all audio files
pub fn test_audio_loading_system(
    asset_server: Res<AssetServer>,
    mut diagnostic_results: ResMut<AudioDiagnosticResults>,
    audio_assets: Res<Assets<AudioSource>>,
) {
    if diagnostic_results.checked {
        return;
    }

    info!("=== Starting Audio Diagnostic ===");
    
    // Test music files (OGG)
    let music_files = [
        "audio/music/menu_theme.ogg",
        "audio/music/game_theme.ogg",
        "audio/music/victory_theme.ogg",
    ];
    
    for file in music_files.iter() {
        let handle = asset_server.load(*file);
        let loaded = audio_assets.get(&handle).is_some();
        let status = if loaded { "OK" } else { "Not loaded yet" };
        info!("Music file {}: {}", file, status);
        diagnostic_results.music_files.push((file.to_string(), loaded, status.to_string()));
    }
    
    // Test SFX files (OGG) - Try loading individually to isolate problem files
    let sfx_files = [
        "audio/sfx/ball_hit_paddle.ogg",
        "audio/sfx/ball_hit_wall.ogg",
        "audio/sfx/brick_hit.ogg",
        "audio/sfx/brick_destroy.ogg",
        "audio/sfx/powerup_collect.ogg",
        "audio/sfx/life_lost.ogg",
        "audio/sfx/game_over.ogg",
        "audio/sfx/victory.ogg",
        "audio/sfx/menu_select.ogg",
    ];
    
    for file in sfx_files.iter() {
        info!("Attempting to load: {}", file);
        
        // Try to load the file
        let handle: Handle<AudioSource> = asset_server.load(*file);
        
        // Check if it's in the assets
        let loaded = audio_assets.get(&handle).is_some();
        
        if loaded {
            info!("  ✓ Successfully loaded: {}", file);
            diagnostic_results.sfx_files.push((file.to_string(), true, "OK".to_string()));
        } else {
            warn!("  ✗ Failed to load or not ready: {}", file);
            diagnostic_results.sfx_files.push((file.to_string(), false, "Failed to load".to_string()));
        }
    }
    
    diagnostic_results.checked = true;
    info!("=== Audio Diagnostic Complete ===");
}

/// Display diagnostic results on screen
pub fn display_diagnostic_results(
    mut commands: Commands,
    diagnostic_results: Res<AudioDiagnosticResults>,
    query: Query<Entity, With<AudioDiagnosticUi>>,
) {
    if !diagnostic_results.checked {
        return;
    }
    
    // Remove old UI
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Create diagnostic UI
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(10.0),
                top: Val::Px(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            ..default()
        },
        AudioDiagnosticUi,
    ))
    .with_children(|parent| {
        // Title
        parent.spawn(TextBundle::from_section(
            "AUDIO DIAGNOSTIC RESULTS",
            TextStyle {
                font_size: 24.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Music files
        parent.spawn(TextBundle::from_section(
            "\nMusic Files (OGG):",
            TextStyle {
                font_size: 18.0,
                color: Color::srgb(0.7, 0.7, 1.0),
                ..default()
            },
        ));
        
        for (file, loaded, status) in &diagnostic_results.music_files {
            let color = if *loaded { Color::srgb(0.0, 1.0, 0.0) } else { Color::srgb(1.0, 1.0, 0.0) };
            parent.spawn(TextBundle::from_section(
                format!("  {} - {}", file, status),
                TextStyle {
                    font_size: 14.0,
                    color,
                    ..default()
                },
            ));
        }
        
        // SFX files
        parent.spawn(TextBundle::from_section(
            "\nSound Effect Files (OGG):",
            TextStyle {
                font_size: 18.0,
                color: Color::srgb(0.7, 0.7, 1.0),
                ..default()
            },
        ));
        
        for (file, loaded, status) in &diagnostic_results.sfx_files {
            let color = if *loaded { Color::srgb(0.0, 1.0, 0.0) } else { Color::srgb(1.0, 0.0, 0.0) };
            parent.spawn(TextBundle::from_section(
                format!("  {} - {}", file, status),
                TextStyle {
                    font_size: 14.0,
                    color,
                    ..default()
                },
            ));
        }
        
        // Instructions
        parent.spawn(TextBundle::from_section(
            "\nPress F10 to hide this diagnostic",
            TextStyle {
                font_size: 12.0,
                color: Color::srgb(0.5, 0.5, 0.5),
                ..default()
            },
        ));
    });
}

/// Hide diagnostic with F10
pub fn toggle_diagnostic_display(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    query: Query<Entity, With<AudioDiagnosticUi>>,
) {
    if keyboard.just_pressed(KeyCode::F10) {
        for entity in query.iter() {
            commands.entity(entity).despawn_recursive();
        }
    }
}