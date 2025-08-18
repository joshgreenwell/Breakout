# Breakout Release Packaging Script
# Creates a distributable zip file of the game

Write-Host "Breakout Release Packager" -ForegroundColor Cyan
Write-Host "=========================" -ForegroundColor Cyan
Write-Host ""

# Build release version
Write-Host "Building release version..." -ForegroundColor Yellow
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

# Create release directory
$releaseDir = "breakout-release"
$version = "1.0.0"
$zipName = "Breakout-v$version-Windows.zip"

Write-Host "Creating release directory..." -ForegroundColor Yellow
if (Test-Path $releaseDir) {
    Remove-Item -Path $releaseDir -Recurse -Force
}
New-Item -ItemType Directory -Path $releaseDir | Out-Null

# Copy files
Write-Host "Copying game files..." -ForegroundColor Yellow
Copy-Item "target\release\breakout.exe" -Destination $releaseDir
Copy-Item "assets" -Destination $releaseDir -Recurse

# Create README
Write-Host "Creating README..." -ForegroundColor Yellow
@"
Breakout - Classic Arcade Game v$version
=====================================

A modern implementation of the classic Breakout arcade game built with Rust and Bevy.

QUICK START:
-----------
1. Extract all files to a folder
2. Double-click breakout.exe to play
3. Press SPACE to start

CONTROLS:
--------
Gameplay:
- Arrow Keys or A/D: Move paddle
- Mouse: Move paddle (alternative)
- Space: Launch ball / Start game
- P: Pause/Resume
- R: Restart (when game over)
- ESC: Exit

Audio (during pause):
- M: Toggle music
- S: Toggle sound effects

FEATURES:
--------
- 5 progressive difficulty levels
- 6 power-ups (Fire, Frost, Speed, Multi-ball, Wide paddle, Paddle speed)
- Multiple brick types with varying health
- Background music and sound effects
- Score tracking and lives system

SYSTEM REQUIREMENTS:
-------------------
- Windows 10 or later (64-bit)
- Graphics card with DirectX 12 or Vulkan support
- 100 MB free disk space
- 2 GB RAM

TROUBLESHOOTING:
---------------
If the game doesn't start:
1. Ensure your graphics drivers are up to date
2. Try running as administrator
3. Check that the assets folder is in the same directory as breakout.exe

If you hear no sound:
- The game uses OGG format for audio
- Press P to pause, then M/S to toggle music/sound

CREDITS:
-------
Developed by: The Mindful Pug
Built with: Rust & Bevy Game Engine
Original Breakout: Atari (1976)

Copyright (c) 2025 The Mindful Pug

Enjoy the game!
"@ | Out-File -FilePath "$releaseDir\README.txt" -Encoding UTF8

# Create version info
Write-Host "Creating version info..." -ForegroundColor Yellow
@{
    Version = $version
    BuildDate = Get-Date -Format "yyyy-MM-dd"
    Platform = "Windows x64"
} | ConvertTo-Json | Out-File -FilePath "$releaseDir\version.json" -Encoding UTF8

# Create the zip file
Write-Host "Creating zip archive..." -ForegroundColor Yellow
if (Test-Path $zipName) {
    Remove-Item $zipName
}

Compress-Archive -Path $releaseDir\* -DestinationPath $zipName -CompressionLevel Optimal

# Calculate file sizes
$exeSize = [math]::Round((Get-Item "$releaseDir\breakout.exe").Length / 1MB, 2)
$zipSize = [math]::Round((Get-Item $zipName).Length / 1MB, 2)

# Summary
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Release package created successfully!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Package Details:" -ForegroundColor Cyan
Write-Host "  Version: $version"
Write-Host "  Executable Size: $exeSize MB"
Write-Host "  Package Size: $zipSize MB"
Write-Host "  Output File: $zipName"
Write-Host ""
Write-Host "Distribution Options:" -ForegroundColor Yellow
Write-Host "  1. Upload $zipName to GitHub Releases"
Write-Host "  2. Upload to itch.io or Game Jolt"
Write-Host "  3. Share via cloud storage"
Write-Host ""
Write-Host "The package contains:" -ForegroundColor Cyan
Get-ChildItem $releaseDir | Select-Object Name, @{Name="Size (MB)";Expression={[math]::Round($_.Length/1MB, 2)}}