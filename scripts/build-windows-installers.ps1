# Build Windows .msi (WiX) and .exe (NSIS) installers for Orynthia
$ErrorActionPreference = "Stop"

Write-Host "Building Orynthia Windows installers (.msi and .exe)..." -ForegroundColor Cyan

# 1. Build MSI via cargo-wix if WiX Toolset is available, or dx bundle
dx bundle -p desktop --release --package-types msi --package-types nsis --out-dir dist/windows

if (Get-Command cargo-wix -ErrorAction SilentlyContinue) {
    if (-not (Test-Path "packages/desktop/wix/main.wxs")) {
        Push-Location packages/desktop
        cargo wix init
        Pop-Location
    }
    Push-Location packages/desktop
    cargo wix --nocapture
    Pop-Location
}

Write-Host "Windows installers written to dist/windows and target/wix/" -ForegroundColor Green
