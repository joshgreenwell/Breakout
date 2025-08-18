# Audio Conversion Guide

## Overview
This guide documents the audio conversion process for Breakout game assets. The game uses OGG format for both music and sound effects to ensure maximum compatibility with the Bevy engine.

## Audio Format Requirements

### Music Files
- **Format**: OGG Vorbis
- **Quality**: 5 (balanced quality/size)
- **Location**: `assets/audio/music/`

### Sound Effects
- **Format**: OGG Vorbis (converted from 16-bit WAV)
- **Sample Rate**: 44100 Hz
- **Location**: `assets/audio/sfx/`

## Conversion Process

### Using FFmpeg

1. **Install FFmpeg** (if not already installed):
   ```bash
   # Windows
   winget install ffmpeg
   
   # Or download from: https://ffmpeg.org/download.html
   ```

2. **Convert WAV to OGG**:
   ```bash
   cd assets\audio\sfx
   for %f in (16bit\*.wav) do ffmpeg -i "%f" -c:a libvorbis -q:a 5 "%~nf.ogg" -y
   ```

### Using Audacity

1. Open Audacity
2. File → Import → Audio → Select WAV files
3. For each file:
   - File → Export → Export Audio
   - Format: Ogg Vorbis
   - Quality: 5
   - Save to `assets/audio/sfx/`

### Using Online Converters

1. Visit https://cloudconvert.com/wav-to-ogg or https://convertio.co/wav-ogg/
2. Upload WAV files from `assets/audio/sfx/16bit/`
3. Convert to OGG format
4. Download and place in `assets/audio/sfx/`

## Batch Conversion Script

For Windows users, a batch script can automate the conversion:

```batch
@echo off
echo Converting WAV files to OGG format for Bevy compatibility
echo ============================================================

REM Check if ffmpeg is available
where ffmpeg >nul 2>&1
if %errorlevel% neq 0 (
    echo ERROR: ffmpeg is not installed or not in PATH
    echo Please install ffmpeg from https://ffmpeg.org/download.html
    pause
    exit /b 1
)

cd assets\audio\sfx

echo Converting WAV files from 16bit folder to OGG format...
for %%f in (16bit\*.wav) do (
    echo Converting %%~nxf to %%~nf.ogg
    ffmpeg -i "%%f" -c:a libvorbis -q:a 5 "%%~nf.ogg" -y -loglevel error
    if %errorlevel% equ 0 (
        echo   [OK] %%~nf.ogg created successfully
    ) else (
        echo   [FAIL] Failed to convert %%~nxf
    )
)

echo Conversion complete!
pause
```

## Python WAV Verification Script

To verify WAV file formats before conversion:

```python
#!/usr/bin/env python3
import wave
import os
from pathlib import Path

def check_wav_file(filepath):
    """Check if a WAV file is in the correct format for Bevy."""
    try:
        with wave.open(str(filepath), 'rb') as wav:
            channels = wav.getnchannels()
            sample_width = wav.getsampwidth()
            framerate = wav.getframerate()
            n_frames = wav.getnframes()
            compression = wav.getcomptype()
            
            bit_depth = sample_width * 8
            
            is_compatible = (
                compression == 'NONE' and  # Must be uncompressed PCM
                bit_depth == 16  # Must be 16-bit
            )
            
            return {
                'filename': os.path.basename(filepath),
                'channels': channels,
                'bit_depth': bit_depth,
                'sample_rate': framerate,
                'compression': compression,
                'frames': n_frames,
                'duration': n_frames / framerate,
                'compatible': is_compatible
            }
    except Exception as e:
        return {
            'filename': os.path.basename(filepath),
            'error': str(e)
        }

def main():
    sfx_dir = Path('assets/audio/sfx')
    
    if not sfx_dir.exists():
        print(f"Directory {sfx_dir} does not exist!")
        return
    
    print("=" * 60)
    print("WAV File Format Check for Bevy Compatibility")
    print("=" * 60)
    print("\nBevy requires: 16-bit PCM WAV files (uncompressed)\n")
    
    wav_files = list(sfx_dir.glob('*.wav'))
    
    if not wav_files:
        print(f"No WAV files found in {sfx_dir}")
        return
    
    all_compatible = True
    
    for wav_file in sorted(wav_files):
        info = check_wav_file(wav_file)
        
        if 'error' in info:
            print(f"[ERROR] {info['filename']}: {info['error']}")
            all_compatible = False
        else:
            status = "[OK]" if info['compatible'] else "[FAIL]"
            print(f"{status} {info['filename']}:")
            print(f"    Bit depth: {info['bit_depth']}-bit")
            print(f"    Sample rate: {info['sample_rate']} Hz")
            print(f"    Channels: {info['channels']}")
            print(f"    Duration: {info['duration']:.2f} seconds")
            
            if not info['compatible']:
                all_compatible = False
                if info['bit_depth'] != 16:
                    print(f"    WARNING: Bit depth is {info['bit_depth']}, needs to be 16")
    
    print("=" * 60)
    if all_compatible:
        print("[SUCCESS] All WAV files are compatible with Bevy!")
    else:
        print("[FAILED] Some files need conversion to 16-bit PCM format")
    print("=" * 60)

if __name__ == "__main__":
    main()
```

## Troubleshooting

### Common Issues

1. **UnrecognizedFormat Error**: The WAV files are not in 16-bit PCM format. Convert them using the methods above.

2. **No Sound**: Ensure the OGG files are in the correct directory (`assets/audio/sfx/`)

3. **FFmpeg Not Found**: Install FFmpeg and ensure it's in your system PATH

### File Locations

- **Original WAV files**: `assets/audio/sfx/16bit/` and `assets/audio/sfx/24bit/`
- **Converted OGG files**: `assets/audio/sfx/`
- **Music files**: `assets/audio/music/`

## Current Audio Files

The game uses the following sound effects:
- `ball_hit_paddle.ogg` - Ball hitting paddle
- `ball_hit_wall.ogg` - Ball hitting walls
- `brick_hit.ogg` - Brick taking damage
- `brick_destroy.ogg` - Brick being destroyed
- `powerup_collect.ogg` - Collecting powerups
- `life_lost.ogg` - Losing a life
- `game_over.ogg` - Game over
- `victory.ogg` - Level victory
- `menu_select.ogg` - Menu selection

And the following music tracks:
- `menu_theme.ogg` - Main menu music
- `game_theme.ogg` - Gameplay music
- `victory_theme.ogg` - Victory screen music