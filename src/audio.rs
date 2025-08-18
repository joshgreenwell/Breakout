//! Audio system for managing game sounds and music

use crate::components::GameStatus;
use bevy::prelude::*;

/// Resource containing all audio handles
#[derive(Resource)]
pub struct GameAudio {
    // Music - using Option to handle missing files
    pub menu_music: Option<Handle<AudioSource>>,
    pub game_music: Option<Handle<AudioSource>>,
    pub victory_music: Option<Handle<AudioSource>>,

    // Sound effects - using Option to handle missing files
    pub ball_hit_paddle: Option<Handle<AudioSource>>,
    pub ball_hit_wall: Option<Handle<AudioSource>>,
    pub brick_hit: Option<Handle<AudioSource>>,
    pub brick_destroy: Option<Handle<AudioSource>>,
    pub powerup_collect: Option<Handle<AudioSource>>,
    pub life_lost: Option<Handle<AudioSource>>,
    pub game_over: Option<Handle<AudioSource>>,
    pub victory: Option<Handle<AudioSource>>,
    pub menu_select: Option<Handle<AudioSource>>,
}

/// Component to track playing music
#[derive(Component)]
pub struct BackgroundMusic;

/// Component to track sound effect entities
#[derive(Component)]
pub struct SoundEffect;

/// Audio settings resource
#[derive(Resource)]
pub struct AudioSettings {
    pub music_enabled: bool,
    pub music_volume: f32,
    pub sfx_enabled: bool,
    pub sfx_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_enabled: true,
            music_volume: 0.3,
            sfx_enabled: true,
            sfx_volume: 0.5,
        }
    }
}

/// Load all audio assets
pub fn load_audio_system(mut commands: Commands, asset_server: Res<AssetServer>) {
    info!("Loading all audio assets");
    info!(
        "Note: Sound effects now use OGG format. If missing, convert from assets/audio/sfx/16bit/"
    );

    let audio = GameAudio {
        // Load music (OGG files)
        menu_music: Some(asset_server.load("audio/music/menu_theme.ogg")),
        game_music: Some(asset_server.load("audio/music/game_theme.ogg")),
        victory_music: Some(asset_server.load("audio/music/victory_theme.ogg")),

        // Load sound effects (OGG format to avoid WAV compatibility issues)
        // These files need to be converted from the WAV files in 16bit folder
        ball_hit_paddle: Some(asset_server.load("audio/sfx/ball_hit_paddle.ogg")),
        ball_hit_wall: Some(asset_server.load("audio/sfx/ball_hit_wall.ogg")),
        brick_hit: Some(asset_server.load("audio/sfx/brick_hit.ogg")),
        brick_destroy: Some(asset_server.load("audio/sfx/brick_destroy.ogg")),
        powerup_collect: Some(asset_server.load("audio/sfx/powerup_collect.ogg")),
        life_lost: Some(asset_server.load("audio/sfx/life_lost.ogg")),
        game_over: Some(asset_server.load("audio/sfx/game_over.ogg")),
        victory: Some(asset_server.load("audio/sfx/victory.ogg")),
        menu_select: Some(asset_server.load("audio/sfx/menu_select.ogg")),
    };

    commands.insert_resource(audio);
}

/// System to manage background music based on game state
pub fn manage_music_system(
    mut commands: Commands,
    game_status: Res<State<GameStatus>>,
    audio: Res<GameAudio>,
    settings: Res<AudioSettings>,
    music_query: Query<Entity, With<BackgroundMusic>>,
    mut last_status: Local<Option<GameStatus>>,
) {
    let current_status = *game_status.get();

    // Stop music if disabled
    if !settings.music_enabled {
        for entity in music_query.iter() {
            commands.entity(entity).despawn();
        }
        *last_status = Some(current_status);
        return;
    }

    // Only change music if status changed
    if last_status.as_ref() != Some(&current_status) {
        // Stop current music
        for entity in music_query.iter() {
            commands.entity(entity).despawn();
        }

        // Play new music based on status
        let music_handle = match current_status {
            GameStatus::Menu => audio.menu_music.clone(),
            GameStatus::Playing => audio.game_music.clone(),
            GameStatus::Victory => audio.victory_music.clone(),
            GameStatus::GameOver => None, // No music on game over, just the sound effect
            GameStatus::Paused => return, // Keep current music when paused
        };

        // Only spawn audio if we have a valid handle
        if let Some(handle) = music_handle {
            commands.spawn((
                AudioBundle {
                    source: handle,
                    settings: PlaybackSettings::LOOP
                        .with_volume(bevy::audio::Volume::new(settings.music_volume)),
                },
                BackgroundMusic,
            ));
        }

        *last_status = Some(current_status);
    }
}

/// Clean up finished sound effects
pub fn cleanup_sound_effects_system(
    mut commands: Commands,
    sound_query: Query<(Entity, &AudioSink), With<SoundEffect>>,
) {
    for (entity, sink) in sound_query.iter() {
        if sink.empty() {
            commands.entity(entity).despawn();
        }
    }
}

/// Events for triggering sounds
#[derive(Event, Debug)]
pub enum SoundEvent {
    BallHitPaddle,
    BallHitWall,
    BrickHit,
    BrickDestroy,
    PowerupCollect,
    LifeLost,
    GameOver,
    Victory,
    MenuSelect,
}

/// System to handle sound events
pub fn handle_sound_events_system(
    mut commands: Commands,
    audio: Res<GameAudio>,
    settings: Res<AudioSettings>,
    mut sound_events: EventReader<SoundEvent>,
    audio_assets: Res<Assets<AudioSource>>,
) {
    if !settings.sfx_enabled {
        // Clear events if sound effects are disabled
        sound_events.clear();
        return;
    }

    for event in sound_events.read() {
        let (sound_handle, event_name) = match event {
            SoundEvent::BallHitPaddle => (audio.ball_hit_paddle.clone(), "BallHitPaddle"),
            SoundEvent::BallHitWall => (audio.ball_hit_wall.clone(), "BallHitWall"),
            SoundEvent::BrickHit => (audio.brick_hit.clone(), "BrickHit"),
            SoundEvent::BrickDestroy => (audio.brick_destroy.clone(), "BrickDestroy"),
            SoundEvent::PowerupCollect => (audio.powerup_collect.clone(), "PowerupCollect"),
            SoundEvent::LifeLost => (audio.life_lost.clone(), "LifeLost"),
            SoundEvent::GameOver => (audio.game_over.clone(), "GameOver"),
            SoundEvent::Victory => (audio.victory.clone(), "Victory"),
            SoundEvent::MenuSelect => (audio.menu_select.clone(), "MenuSelect"),
        };

        // Play the sound if we have a valid handle AND the asset is loaded
        if let Some(handle) = sound_handle {
            // Check if the audio asset is actually loaded before trying to play it
            if audio_assets.get(&handle).is_some() {
                commands.spawn((
                    AudioBundle {
                        source: handle,
                        settings: PlaybackSettings::DESPAWN
                            .with_volume(bevy::audio::Volume::new(settings.sfx_volume)),
                    },
                    SoundEffect,
                ));
            } else {
                warn!(
                    "Sound effect {} not loaded yet or failed to load",
                    event_name
                );
            }
        }
    }
}
