@echo off
echo Creating Breakout Release Package...
echo =====================================

REM Build the release version
echo Building release version...
cargo build --release
if %errorlevel% neq 0 (
    echo Build failed!
    pause
    exit /b 1
)

REM Create release directory
set RELEASE_DIR=breakout-release
echo.
echo Creating release directory: %RELEASE_DIR%
if exist %RELEASE_DIR% rmdir /s /q %RELEASE_DIR%
mkdir %RELEASE_DIR%

REM Copy executable
echo Copying executable...
copy target\release\breakout.exe %RELEASE_DIR%\

REM Copy assets folder
echo Copying assets...
xcopy /E /I /Y assets %RELEASE_DIR%\assets

REM Create a README for the release
echo Creating release README...
(
echo Breakout - Classic Arcade Game
echo ===============================
echo.
echo A modern implementation of the classic Breakout arcade game.
echo.
echo HOW TO PLAY:
echo ------------
echo 1. Double-click breakout.exe to start the game
echo 2. Press SPACE to start playing
echo 3. Use Arrow Keys or A/D to move the paddle
echo 4. Press P to pause
echo 5. Press ESC to exit
echo.
echo CONTROLS:
echo ---------
echo - Arrow Keys / A,D: Move paddle
echo - Space: Launch ball / Start game
echo - P: Pause/Resume
echo - M: Toggle music ^(during pause^)
echo - S: Toggle sound effects ^(during pause^)
echo - R: Restart ^(when game over^)
echo - ESC: Exit game
echo.
echo SYSTEM REQUIREMENTS:
echo -------------------
echo - Windows 10 or later
echo - DirectX 12 or Vulkan support
echo - 100 MB free disk space
echo - 2 GB RAM minimum
echo.
echo Copyright ^(c^) 2025 The Mindful Pug
echo.
echo Enjoy the game!
) > %RELEASE_DIR%\README.txt

REM Check if all required files exist
echo.
echo Verifying release package...
set ERROR=0

if not exist %RELEASE_DIR%\breakout.exe (
    echo ERROR: breakout.exe not found!
    set ERROR=1
)

if not exist %RELEASE_DIR%\assets (
    echo ERROR: assets folder not found!
    set ERROR=1
)

if %ERROR% equ 0 (
    echo.
    echo =====================================
    echo Release package created successfully!
    echo Location: %RELEASE_DIR%\
    echo =====================================
    echo.
    echo The release folder contains:
    dir /b %RELEASE_DIR%
    echo.
    echo You can now:
    echo 1. Zip the %RELEASE_DIR% folder to distribute
    echo 2. Test the game by running %RELEASE_DIR%\breakout.exe
) else (
    echo.
    echo ERROR: Release package creation failed!
)

pause