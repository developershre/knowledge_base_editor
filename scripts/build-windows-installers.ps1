# Build Windows .msi (WiX) and .exe (NSIS) installers for Orynthia with app icons everywhere
$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$cargoToml = Get-Content -Raw -Path (Join-Path $repoRoot "Cargo.toml")
if ($cargoToml -match '(?ms)^\[workspace\.package\].*?^\s*version\s*=\s*"([^"]+)"') {
    $appVersion = $Matches[1]
} else {
    throw "Could not read [workspace.package] version from Cargo.toml"
}
$iconPath = Join-Path $repoRoot "packages\desktop\assets\logo.ico"
$outDir = Join-Path $repoRoot "dist\windows"

Write-Host "Building Orynthia v$appVersion Windows installers (.msi and .exe)..." -ForegroundColor Cyan

# Clean stale bundle staging dir so dx bundle copies all assets cleanly
$bundleWinDir = Join-Path $repoRoot "target\dx\orynthia\bundle\windows"
if (Test-Path $bundleWinDir) {
    Remove-Item -Recurse -Force $bundleWinDir
}

# 1. Build app binary (with embedded .ico via Dioxus.toml) + initial WiX/NSIS bundle scripts
dx bundle -p desktop --release --package-types msi --package-types nsis --out-dir dist/windows
if ($LASTEXITCODE -ne 0) { throw "dx bundle failed with exit code $LASTEXITCODE" }

# Locate dx-cached WiX 3 and NSIS tools (or fall back to PATH)
$wixDir = Join-Path $env:USERPROFILE ".dx\tools\wix314"
$candle = if (Test-Path (Join-Path $wixDir "candle.exe")) { Join-Path $wixDir "candle.exe" } else { "candle.exe" }
$light = if (Test-Path (Join-Path $wixDir "light.exe")) { Join-Path $wixDir "light.exe" } else { "light.exe" }

$nsisDir = Join-Path $env:USERPROFILE ".dx\tools\nsis-3.11"
$makensis = if (Test-Path (Join-Path $nsisDir "makensis.exe")) { Join-Path $nsisDir "makensis.exe" } else { "makensis.exe" }

# 2. Patch WiX .wxs to include ProductIcon, ARPPRODUCTICON (Add/Remove Programs), and Shortcut icons
$msiDir = Join-Path $repoRoot "target\dx\orynthia\bundle\windows\msi"
$wxsPath = Join-Path $msiDir "Orynthia.wxs"
if ((Test-Path $wxsPath) -and (Test-Path $iconPath)) {
    Write-Host "Embedding app icon into WiX MSI (ARPPRODUCTICON & shortcuts)..." -ForegroundColor Cyan
    $wxs = Get-Content -Raw -Path $wxsPath
    if ($wxs -notmatch 'ARPPRODUCTICON') {
        $iconBlock = @"
        <Icon Id="ProductIcon" SourceFile="$iconPath" />
        <Property Id="ARPPRODUCTICON" Value="ProductIcon" />

        <UI>
"@
        $wxs = $wxs -replace '<UI>', $iconBlock
    }
    $wxs = $wxs -replace '(<Shortcut\s+Id="ApplicationShortcut")', '$1 Icon="ProductIcon"'
    $wxs = $wxs -replace '(<Shortcut\s+Id="DesktopShortcut")', '$1 Icon="ProductIcon"'
    [System.IO.File]::WriteAllText($wxsPath, $wxs, [System.Text.UTF8Encoding]::new($false))

    $wixObj = Join-Path $msiDir "Orynthia.wixobj"
    $msiOut = Join-Path $msiDir "Orynthia_${appVersion}_x64.msi"
    & $candle -nologo -arch x64 -out $wixObj $wxsPath
    if ($LASTEXITCODE -ne 0) { throw "candle.exe failed with exit code $LASTEXITCODE" }
    & $light -nologo -ext WixUIExtension -out $msiOut $wixObj
    if ($LASTEXITCODE -ne 0) { throw "light.exe failed with exit code $LASTEXITCODE" }
    Copy-Item -Force $msiOut (Join-Path $outDir "Orynthia_${appVersion}_x64.msi")
}

# 3. Patch NSIS .nsi to include MUI_ICON, MUI_UNICON, DisplayIcon, LegalCopyright, and safe WebView2 check
$nsisBundleDir = Join-Path $repoRoot "target\dx\orynthia\bundle\windows\nsis"
$nsiPath = Join-Path $nsisBundleDir "Orynthia.nsi"
if ((Test-Path $nsiPath) -and (Test-Path $iconPath)) {
    Write-Host "Patching NSIS setup .exe (icons, DisplayIcon, WebView2 check)..." -ForegroundColor Cyan
    $nsi = Get-Content -Raw -Path $nsiPath

    if ($nsi -notmatch 'MUI_ICON') {
        $nsiIcons = @"
!define MUI_ICON "$iconPath"
!define MUI_UNICON "$iconPath"
!define MUI_ABORTWARNING
"@
        $nsi = $nsi -replace '!define MUI_ABORTWARNING', $nsiIcons
    }

    if ($nsi -notmatch 'LegalCopyright') {
        $nsi = $nsi -replace '(VIAddVersionKey "CompanyName" "Orynthia")', "`$1`r`nVIAddVersionKey `"LegalCopyright`" `"Copyright (c) Orynthia`""
    }

    if ($nsi -notmatch 'DisplayIcon') {
        $nsi = $nsi -replace '(WriteRegStr SHCTX "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\app\.orynthia\.desktop" \\\r?\n\s*"InstallLocation" "\$INSTDIR")', "`$1`r`n    WriteRegStr SHCTX `"Software\Microsoft\Windows\CurrentVersion\Uninstall\app.orynthia.desktop`" ```r`n        `"DisplayIcon`" `"`$INSTDIR\orynthia.exe`""
        # NSIS line continuation is \, not backtick:
        $nsi = $nsi -replace 'desktop" `\r?\n', "desktop`" \`r`n"
    }

    # Only run WebView2 offline installer if WebView2 Runtime is not already installed (avoids UAC/already-installed errors)
    $webview2Pattern = '(?s); WebView2 installation.*?Delete "\$TEMP\\MicrosoftEdgeWebView2RuntimeInstaller_x64\.exe"'
    if ($nsi -match $webview2Pattern) {
        $webview2Safe = @'
    ; WebView2 installation (skip if already installed)
    ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $0 == ""
        ReadRegStr $0 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${EndIf}
    ${If} $0 == ""
        SetOutPath "$TEMP"
        File "C:\Users\it_bh\.dx\tools\MicrosoftEdgeWebView2RuntimeInstaller_x64.exe"
        ExecWait '"$TEMP\MicrosoftEdgeWebView2RuntimeInstaller_x64.exe" /silent /install' $0
        Delete "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller_x64.exe"
    ${EndIf}
'@
        $nsi = '!include "LogicLib.nsh"' + "`r`n" + [regex]::Replace($nsi, $webview2Pattern, { param($m) $webview2Safe })
    }

    [System.IO.File]::WriteAllText($nsiPath, $nsi, [System.Text.UTF8Encoding]::new($false))
    & $makensis /V2 $nsiPath
    if ($LASTEXITCODE -ne 0) { throw "makensis.exe failed with exit code $LASTEXITCODE" }
    Copy-Item -Force (Join-Path $nsisBundleDir "Orynthia_${appVersion}_x64-setup.exe") (Join-Path $outDir "Orynthia_${appVersion}_x64-setup.exe")
}

Write-Host "Windows installers with app icons written to dist/windows/" -ForegroundColor Green
