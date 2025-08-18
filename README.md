# Breakout - A Classic Arcade Game in Rust with Bevy

A modern implementation of the classic 1976 Breakout arcade game, built with Rust and the Bevy game engine for high performance and modern game development practices.

## Overview

Breakout is a classic arcade game where players control a paddle to bounce a ball and break bricks. This implementation uses the Bevy ECS (Entity Component System) architecture for clean, modular, and performant game design.

### Features
- Classic arcade gameplay with modern polish
- Smooth paddle controls with keyboard and mouse support
- Realistic ball physics with variable bounce angles
- Multiple brick types with different health and point values
- Power-up system (Wide Paddle, Multi-Ball, Speed boosts, Fire/Frost modes)
- Score tracking and lives system
- Progressive difficulty across levels
- Background music and sound effects
- Developer console for debugging
- Frame-rate independent physics
- Audio volume controls

## Project Structure
```
breakout/
├── src/
│   ├── main.rs              # Entry point and app setup
│   ├── lib.rs               # Module exports
│   ├── components.rs        # ECS components (Ball, Paddle, Brick, etc.)
│   ├── systems.rs           # Game systems (movement, collision, etc.)
│   ├── setup.rs             # Level setup and initialization
│   ├── powerups.rs          # Power-up system implementation
│   ├── audio.rs             # Audio system and sound management
│   ├── audio_controls.rs    # Audio toggle controls
│   ├── assets.rs            # Asset loading and management
│   ├── dev_console.rs       # Developer console for debugging
│   └── profiling.rs         # Performance profiling utilities
├── assets/
│   ├── sprites/             # Game sprites (ball, bricks, paddle, etc.)
│   ├── audio/               # Music and sound effects
│   └── icon/                # Application icons
├── docs/                    # Documentation
│   ├── GAME_RULES.md        # Detailed game rules
│   ├── GAME_MATH.md         # Mathematical formulas and physics
│   ├── ASSET_SPECIFICATIONS.md # Asset format requirements
│   ├── DEV_CONSOLE.md       # Developer console guide
│   └── PROFILING.md         # Performance profiling guide
├── tests/                   # Integration tests
├── Cargo.toml               # Rust dependencies
└── README.md                # This file
```

## Prerequisites

- Rust 1.70 or higher
- Cargo (comes with Rust)

## Installation

1. **Install Rust** (if not already installed):
   ```bash
   # Windows
   # Download and run: https://www.rust-lang.org/tools/install
   
   # macOS/Linux
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone the repository**:
   ```bash
   git clone https://github.com/yourusername/breakout.git
   cd breakout
   ```

3. **Build the project**:
   ```bash
   cargo build --release
   ```

## Running the Game

### Development mode (with debug info):
```bash
cargo run
```

### Release mode (optimized):
```bash
cargo run --release
```

## Controls

### Gameplay
- **←/→ Arrow Keys** or **A/D**: Move paddle left/right
- **Mouse**: Move paddle (alternative control)
- **Spacebar**: Launch ball / Start game
- **P**: Pause/Resume game
- **R**: Restart level (when game over)
- **ESC**: Exit to main menu

### Audio Controls (during pause)
- **M**: Toggle music on/off
- **S**: Toggle sound effects on/off

### Developer Console
- **F1**: Toggle developer console (shows FPS, entity counts, collision info)

## Running Tests

Run all tests:
```bash
cargo test
```

Run tests with output:
```bash
cargo test -- --nocapture
```

Run specific test module:
```bash
cargo test game::physics
```

## Development

### Building for Development
```bash
cargo build
```

### Checking code without building:
```bash
cargo check
```

### Format code:
```bash
cargo fmt
```

### Run linter:
```bash
cargo clippy
```

### Generate documentation:
```bash
cargo doc --open
```

## Game Documentation

- **[GAME_RULES.md](docs/GAME_RULES.md)** - Complete game rules, mechanics, and gameplay details
- **[GAME_MATH.md](docs/GAME_MATH.md)** - Mathematical formulas for physics, collisions, and game calculations
- **[DEV_CONSOLE.md](docs/DEV_CONSOLE.md)** - Developer console usage and commands
- **[ASSET_SPECIFICATIONS.md](docs/ASSET_SPECIFICATIONS.md)** - Asset format requirements and specifications
- **[PROFILING.md](docs/PROFILING.md)** - Performance profiling and optimization guide

## Dependencies

The project uses the following main dependencies:
- **[Bevy](https://bevyengine.org/)** (v0.14) - Modern game engine with ECS architecture
- **rand** (v0.8) - Random number generation for game mechanics
- **winres** (build dependency) - Windows resource compilation for icons

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Original Breakout game by Atari (1976)
- Designed by Nolan Bushnell and Steve Bristow
- Prototyped by Steve Wozniak with Steve Jobs
