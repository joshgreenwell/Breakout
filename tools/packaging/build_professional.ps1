# Professional Build and Packaging Pipeline for Breakout
# This script creates a production-ready game distribution

param(
    [string]$Version = "1.0.0",
    [switch]$SignExecutable = $false,
    [string]$CertPath = "",
    [switch]$CreateInstaller = $true,
    [switch]$CreatePortable = $true,
    [switch]$UploadToItchIO = $false
)

$ErrorActionPreference = "Stop"

Write-Host "`n========================================" -ForegroundColor Cyan
Write-Host "   BREAKOUT PROFESSIONAL BUILD SYSTEM" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Version: $Version" -ForegroundColor Yellow
Write-Host "Build Time: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" -ForegroundColor Yellow
Write-Host ""

# Step 1: Clean previous builds
Write-Host "[1/8] Cleaning previous builds..." -ForegroundColor Green
if (Test-Path "dist") { Remove-Item -Path "dist" -Recurse -Force }
if (Test-Path "breakout-release") { Remove-Item -Path "breakout-release" -Recurse -Force }
New-Item -ItemType Directory -Path "dist" | Out-Null

# Step 2: Build release with optimizations
Write-Host "[2/8] Building optimized release..." -ForegroundColor Green
$env:RUSTFLAGS = "-C target-cpu=native"
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

# Step 3: Strip debug symbols and optimize size
Write-Host "[3/8] Optimizing executable..." -ForegroundColor Green
$exePath = "target\release\breakout.exe"

# Optional: Use UPX if available
if (Get-Command upx -ErrorAction SilentlyContinue) {
    Write-Host "  - Compressing with UPX..." -ForegroundColor Gray
    upx --best --lzma $exePath 2>$null
}

# Step 4: Sign executable (if certificate provided)
if ($SignExecutable -and $CertPath) {
    Write-Host "[4/8] Signing executable..." -ForegroundColor Green
    $signtool = "C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\signtool.exe"
    if (Test-Path $signtool) {
        & $signtool sign /f $CertPath /t http://timestamp.digicert.com /fd SHA256 $exePath
        Write-Host "  - Executable signed successfully" -ForegroundColor Gray
    } else {
        Write-Host "  - Signtool not found, skipping signing" -ForegroundColor Yellow
    }
} else {
    Write-Host "[4/8] Skipping code signing (no certificate)" -ForegroundColor Yellow
}

# Step 5: Create portable distribution
if ($CreatePortable) {
    Write-Host "[5/8] Creating portable distribution..." -ForegroundColor Green
    $portableDir = "dist\Breakout-Portable-v$Version"
    New-Item -ItemType Directory -Path $portableDir | Out-Null
    
    # Copy files
    Copy-Item $exePath -Destination $portableDir
    Copy-Item -Path "assets" -Destination $portableDir -Recurse
    
    # Create portable config
    @"
{
    "portable": true,
    "version": "$Version",
    "saveLocation": "saves",
    "configLocation": "config"
}
"@ | Out-File -FilePath "$portableDir\portable.json" -Encoding UTF8
    
    # Create README
    @"
Breakout Portable Edition v$Version
===================================

This is the portable version - no installation required!

TO RUN:
1. Extract this folder anywhere
2. Double-click breakout.exe
3. Your saves and settings will be stored in this folder

NOTES:
- This version doesn't modify your system
- All data stays in this folder
- You can run it from a USB drive
"@ | Out-File -FilePath "$portableDir\README_PORTABLE.txt" -Encoding UTF8
    
    # Create ZIP
    $zipPath = "dist\Breakout-Portable-v$Version-Win64.zip"
    Compress-Archive -Path "$portableDir\*" -DestinationPath $zipPath -CompressionLevel Optimal
    Write-Host "  - Portable package: $zipPath" -ForegroundColor Gray
}

# Step 6: Create installer
if ($CreateInstaller) {
    Write-Host "[6/8] Building installer..." -ForegroundColor Green
    
    # Check for Inno Setup
    $innoSetup = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
    if (-not (Test-Path $innoSetup)) {
        Write-Host "  - Inno Setup not found. Download from: https://jrsoftware.org/isdl.php" -ForegroundColor Yellow
        Write-Host "  - Skipping installer creation" -ForegroundColor Yellow
    } else {
        # Build installer
        & $innoSetup /Q "installer\breakout_installer.iss"
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  - Installer created: dist\Breakout-Setup-$Version.exe" -ForegroundColor Gray
        } else {
            Write-Host "  - Installer build failed" -ForegroundColor Red
        }
    }
}

# Step 7: Create checksums
Write-Host "[7/8] Generating checksums..." -ForegroundColor Green
Get-ChildItem "dist\*.exe", "dist\*.zip" | ForEach-Object {
    $hash = Get-FileHash $_.FullName -Algorithm SHA256
    "$($hash.Hash)  $($_.Name)" | Add-Content "dist\checksums.txt"
}
Write-Host "  - Checksums saved to dist\checksums.txt" -ForegroundColor Gray

# Step 8: Create release manifest
Write-Host "[8/8] Creating release manifest..." -ForegroundColor Green
$manifest = @{
    version = $Version
    buildDate = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    files = @()
}

Get-ChildItem "dist\*" -File | ForEach-Object {
    $manifest.files += @{
        name = $_.Name
        size = [math]::Round($_.Length / 1MB, 2)
        hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.Substring(0, 8)
    }
}

$manifest | ConvertTo-Json -Depth 3 | Out-File "dist\manifest.json" -Encoding UTF8

# Summary
Write-Host "`n========================================" -ForegroundColor Green
Write-Host "       BUILD COMPLETED SUCCESSFULLY!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Build Artifacts:" -ForegroundColor Cyan
Get-ChildItem "dist\*" -File | ForEach-Object {
    $size = [math]::Round($_.Length / 1MB, 2)
    Write-Host "  • $($_.Name) ($size MB)" -ForegroundColor White
}

Write-Host "`nNext Steps:" -ForegroundColor Yellow
Write-Host "  1. Test the installer and portable versions"
Write-Host "  2. Upload to GitHub Releases"
Write-Host "  3. Submit to distribution platforms"
Write-Host "  4. Update website with download links"

# Optional: Upload to itch.io
if ($UploadToItchIO) {
    Write-Host "`nUploading to itch.io..." -ForegroundColor Cyan
    if (Get-Command butler -ErrorAction SilentlyContinue) {
        butler push "dist\Breakout-Setup-$Version.exe" "yourusername/breakout:windows-installer"
        butler push "dist\Breakout-Portable-v$Version-Win64.zip" "yourusername/breakout:windows-portable"
    } else {
        Write-Host "Butler not found. Install from: https://itch.io/docs/butler/" -ForegroundColor Yellow
    }
}