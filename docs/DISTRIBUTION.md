# Breakout Game Distribution Guide

## Creating a Standalone Executable

### Prerequisites
- Rust toolchain installed
- All game assets in the `assets/` folder
- Windows build tools (for Windows icon embedding)

### Build Steps

#### 1. Standard Release Build
```bash
cargo build --release
```
This creates an optimized executable at `target/release/breakout.exe`

#### 2. Create Distribution Package

**Option A: Use PowerShell Script (Recommended)**
```powershell
.\package_release.ps1
```
This automatically:
- Builds the release version
- Creates a release folder
- Copies all required files
- Generates a README
- Creates a zip archive

**Option B: Use Batch Script**
```cmd
create_release.bat
```

**Option C: Manual Process**
```bash
# Build release
cargo build --release

# Create release folder
mkdir breakout-release

# Copy executable
cp target/release/breakout.exe breakout-release/

# Copy assets
cp -r assets breakout-release/

# Create zip (PowerShell)
Compress-Archive -Path breakout-release/* -DestinationPath Breakout-v1.0.0.zip
```

### Distribution Package Structure
```
breakout-release/
├── breakout.exe        # Main executable (~45 MB)
├── assets/             # Game assets
│   ├── audio/          # Music and sound effects
│   ├── sprites/        # Game graphics
│   └── icon/           # Application icons
└── README.txt          # User instructions
```

## Size Optimization

### Current Sizes
- **Executable**: ~45 MB (release build with symbols stripped)
- **Assets**: ~5 MB (sprites and audio)
- **Total Package**: ~50 MB uncompressed, ~20 MB compressed

### Optimization Options

#### 1. Further Binary Size Reduction
Add to `Cargo.toml`:
```toml
[profile.release]
opt-level = "z"         # Optimize for size
lto = true             # Link-time optimization
codegen-units = 1     # Single codegen unit
strip = true          # Strip symbols
panic = "abort"       # Smaller panic handler
```

#### 2. UPX Compression (Optional)
```bash
# Download UPX from https://upx.github.io/
upx --best --lzma breakout.exe
```
This can reduce executable size by 50-70%.

#### 3. Asset Optimization
- Convert PNG sprites to optimized formats
- Reduce audio quality if needed
- Use texture atlases

## Platform-Specific Builds

### Windows
The current build includes:
- Windows icon (via `build.rs` and `winres`)
- Version information
- DirectX 12/Vulkan support

### Linux
```bash
# On Linux system
cargo build --release
# Creates executable at target/release/breakout
```

### macOS
```bash
# On macOS
cargo build --release
# Creates executable at target/release/breakout
# Consider creating .app bundle for distribution
```

## Distribution Channels

### 1. GitHub Releases
1. Create a new release on GitHub
2. Upload the zip file
3. Add release notes with changelog

### 2. itch.io
1. Create project page
2. Upload Windows zip
3. Set pricing (free/paid)
4. Configure Butler for automatic updates

### 3. Steam
1. Register as developer
2. Create Steamworks integration
3. Upload via Steam Pipe
4. Configure store page

### 4. Microsoft Store
1. Package as MSIX
2. Sign with certificate
3. Submit for certification

## System Requirements

### Minimum Requirements
- **OS**: Windows 10 64-bit (version 1809 or later)
- **Processor**: 2 GHz dual-core
- **Memory**: 2 GB RAM
- **Graphics**: DirectX 12 or Vulkan compatible
- **Storage**: 100 MB available space

### Recommended Requirements
- **OS**: Windows 11 64-bit
- **Processor**: 2.5 GHz quad-core
- **Memory**: 4 GB RAM
- **Graphics**: Dedicated GPU with 1 GB VRAM
- **Storage**: 200 MB available space

## Installer Creation (Optional)

### Using Inno Setup
1. Download [Inno Setup](https://jrsoftware.org/isinfo.php)
2. Create script `installer.iss`:
```iss
[Setup]
AppName=Breakout
AppVersion=1.0.0
AppPublisher=The Mindful Pug
DefaultDirName={autopf}\Breakout
DefaultGroupName=Breakout
OutputBaseFilename=BreakoutSetup
Compression=lzma2
SolidCompression=yes

[Files]
Source: "breakout-release\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{group}\Breakout"; Filename: "{app}\breakout.exe"
Name: "{group}\Uninstall Breakout"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Breakout"; Filename: "{app}\breakout.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create desktop shortcut"; GroupDescription: "Additional icons:"
```

### Using WiX Toolset
For MSI installer creation (more complex but professional)

## Code Signing (Recommended)

### Why Sign?
- Prevents Windows SmartScreen warnings
- Builds user trust
- Required for some distribution platforms

### How to Sign
1. Obtain code signing certificate ($200-500/year)
2. Use signtool:
```cmd
signtool sign /t http://timestamp.digicert.com /a breakout.exe
```

## Testing Distribution

### Pre-Release Checklist
- [ ] Game runs on clean Windows installation
- [ ] All assets load correctly
- [ ] Audio plays properly
- [ ] No missing dependencies
- [ ] README is clear and complete
- [ ] Version information is correct
- [ ] Icon displays properly

### Test Environments
1. **Windows 10** (minimum supported)
2. **Windows 11** (latest)
3. **Different graphics cards** (Intel, NVIDIA, AMD)
4. **Antivirus software** compatibility

## Troubleshooting Common Issues

### "Missing DLL" Errors
- Usually Visual C++ redistributables
- Consider static linking or bundling vcredist

### SmartScreen Warnings
- Sign the executable
- Build reputation over time
- Provide clear installation instructions

### Performance Issues
- Check graphics driver compatibility
- Verify DirectX/Vulkan support
- Consider fallback renderer

## Version Management

### Semantic Versioning
- **Major**: Breaking changes (2.0.0)
- **Minor**: New features (1.1.0)
- **Patch**: Bug fixes (1.0.1)

### Update Strategy
1. Maintain changelog
2. Tag releases in git
3. Keep old versions available
4. Consider auto-update mechanism

## License Considerations

The game is MIT licensed, allowing:
- Commercial distribution
- Modification
- Private use
- Distribution of modified versions

Remember to:
- Include LICENSE file
- Credit original Breakout (Atari, 1976)
- Maintain copyright notices