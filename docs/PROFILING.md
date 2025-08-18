# Performance Profiling Guide

This document explains how to use the built-in performance profiling features in the Breakout game.

## Quick Start

The game includes real-time performance monitoring that can be toggled during gameplay:

- **F3** - Toggle FPS counter display (shown by default)
- **F4** - Toggle detailed performance statistics

## Performance Metrics

### FPS Counter
The FPS (Frames Per Second) counter is displayed in the bottom-left corner of the screen. The color indicates performance:
- 🟢 **Green** (60+ FPS) - Excellent performance
- 🟡 **Yellow** (30-59 FPS) - Acceptable performance
- 🔴 **Red** (<30 FPS) - Poor performance, may affect gameplay

### Detailed Statistics
When enabled with F4, you'll see additional metrics:
- **Frame Time** - Time taken to render each frame (in milliseconds)
- **Entity Count** - Total number of entities in the game world

## Performance Warnings

The game automatically logs performance warnings when:
- FPS drops below 30 for sustained periods
- Entity count exceeds 1000 (may indicate a memory leak)

Check the console output for these warnings.

## Profiling in Development

### Enable Debug Logging
Run the game with Rust's debug logging to see performance warnings:
```bash
RUST_LOG=breakout=debug cargo run
```

### Release Mode Testing
Always test performance in release mode for accurate measurements:
```bash
cargo run --release
```

### Using External Profilers

#### Tracy Profiler (Recommended)
1. Add tracy support to Cargo.toml:
```toml
[dependencies]
bevy = { version = "0.14", features = ["trace_tracy"] }
```

2. Run with tracy enabled:
```bash
cargo run --release --features bevy/trace_tracy
```

#### CPU Profiling with perf (Linux)
```bash
cargo build --release
perf record --call-graph=dwarf target/release/breakout
perf report
```

#### Windows Performance Toolkit
Use Windows Performance Analyzer (WPA) for detailed CPU profiling on Windows.

## Common Performance Issues

### High Entity Count
- **Symptom**: Entity count continuously increases
- **Cause**: Entities not being despawned properly (e.g., off-screen balls, powerups)
- **Solution**: Check despawn logic in systems

### Frame Time Spikes
- **Symptom**: Intermittent stuttering
- **Cause**: Expensive operations in update loops
- **Solution**: Profile with tracy to identify slow systems

### Memory Leaks
- **Symptom**: Increasing memory usage over time
- **Check**: Entity count, asset handles, event queues

## Optimization Tips

1. **Batch Operations**: Group similar operations together
2. **Query Filtering**: Use precise query filters to reduce iteration
3. **Asset Management**: Reuse textures and audio handles
4. **Collision Detection**: Implement spatial partitioning for many entities
5. **System Ordering**: Run independent systems in parallel

## Bevy-Specific Diagnostics

The game uses Bevy's built-in diagnostic plugins:
- `FrameTimeDiagnosticsPlugin` - FPS and frame time tracking
- `EntityCountDiagnosticsPlugin` - Entity count monitoring  
- `SystemInformationDiagnosticsPlugin` - System resource usage

## Custom Metrics

To add custom performance metrics:

1. Create a new diagnostic:
```rust
use bevy::diagnostic::{Diagnostic, DiagnosticPath, RegisterDiagnostic};

const BRICKS_DESTROYED: DiagnosticPath = DiagnosticPath::const_new("bricks_destroyed");

app.register_diagnostic(
    Diagnostic::new(BRICKS_DESTROYED)
        .with_max_history_length(60)
);
```

2. Update the metric in your systems:
```rust
diagnostics.add_measurement(&BRICKS_DESTROYED, || bricks_destroyed as f64);
```

## Performance Targets

Recommended performance targets for smooth gameplay:
- **FPS**: 60+ (minimum 30)
- **Frame Time**: <16.67ms (for 60 FPS)
- **Entity Count**: <500 for typical gameplay
- **Memory Usage**: <200MB

## Troubleshooting

### Game Runs Slowly
1. Check if running in debug mode (use `--release`)
2. Verify graphics drivers are up to date
3. Check background processes
4. Review entity count for leaks

### Profiling Not Showing
1. Ensure `ProfilingPlugin` is added to the app
2. Check keyboard shortcuts (F3/F4)
3. Verify UI layer ordering

### Console Warnings
Performance warnings are logged at WARN level. Enable with:
```bash
RUST_LOG=warn cargo run
```

## Contributing

When submitting performance improvements:
1. Include before/after FPS measurements
2. Test in both debug and release modes
3. Document any trade-offs made
4. Add benchmarks for critical paths