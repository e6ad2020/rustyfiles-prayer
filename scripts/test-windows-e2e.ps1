<#
.SYNOPSIS
    Isolated local Windows build, verification, and end-to-end test harness for
    the rustyfiles Dock Widget IPC fork and the standalone rustyfiles-prayer add-on.

.DESCRIPTION
    Never touches your real %APPDATA% or %LOCALAPPDATA% settings.
    -CheckOnly  Runs required workspace, deny, and ARM64 checks on both repos.
    -Cleanup    Stops isolated test processes and removes $ProfileDir.
    -SkipBuild  Skips cargo build and launches existing binaries.
    -Lang       Language passed to rustyfiles-prayer ("en" or "ar").
#>
[CmdletBinding()]
param(
    [string]$RustyfilesDir = (Resolve-Path (Join-Path $PSScriptRoot "..\..\rustyfiles")).Path,
    [string]$ProfileDir = (Join-Path $env:TEMP "rf-widget-test"),
    [ValidateSet("en", "ar")]
    [string]$Lang = "en",
    [switch]$CheckOnly,
    [switch]$Cleanup,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$PrayerDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$RustyfilesExe = Join-Path $RustyfilesDir "target\fast\rustyfiles.exe"
$PrayerExe = Join-Path $PrayerDir "target\release\rustyfiles-prayer.exe"
$AddonsDir = Join-Path $ProfileDir "addons"
$WidgetsDir = Join-Path $AddonsDir "dock-widgets"
$AddonVersion = "0.1.0"
$AddonDir = Join-Path $AddonsDir "rustyfiles-prayer"
$AddonVersionDir = Join-Path $AddonDir $AddonVersion
$InstalledPrayerExe = Join-Path $AddonVersionDir "rustyfiles-prayer.exe"
$InstalledJsonPath = Join-Path $AddonDir "installed.json"
$LookPath = Join-Path $AddonsDir "look.json"
$PrayerConfig = Join-Path $ProfileDir "prayer-config.toml"
$SettingsPath = Join-Path $ProfileDir "settings.toml"

function Stop-PrayerProcesses {
    $QuitTarget = if (Test-Path $InstalledPrayerExe) { $InstalledPrayerExe } elseif (Test-Path $PrayerExe) { $PrayerExe } else { $null }
    if ($QuitTarget) {
        try {
            & $QuitTarget --quit | Out-Null
            Start-Sleep -Milliseconds 300
        } catch {
            Write-Verbose "Failed to send --quit to rustyfiles-prayer: $_"
        }
    }
    Get-Process -Name "rustyfiles-prayer" -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            if ($_.Path -and (($_.Path -ieq $InstalledPrayerExe) -or ($_.Path -ieq $PrayerExe))) {
                Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
            }
        } catch {
            # Ignore access errors for unrelated instances.
        }
    }
}

function Stop-IsolatedProcesses {
    Stop-PrayerProcesses
    # Only stop rustyfiles processes launched from this test build output.
    Get-Process -Name "rustyfiles" -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            if ($_.Path -and ($_.Path -ieq $RustyfilesExe)) {
                Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
            }
        } catch {
            # Ignore access errors for unrelated instances.
        }
    }
}

if ($Cleanup) {
    Write-Host "Stopping isolated test processes..." -ForegroundColor Cyan
    Stop-IsolatedProcesses
    if (Test-Path $ProfileDir) {
        Remove-Item -Path $ProfileDir -Recurse -Force
        Write-Host "Removed isolated profile: $ProfileDir" -ForegroundColor Green
    } else {
        Write-Host "Profile directory already absent: $ProfileDir" -ForegroundColor Yellow
    }
    exit 0
}

if ($CheckOnly) {
    Write-Host "=== Running rustyfiles checks ($RustyfilesDir) ===" -ForegroundColor Cyan
    Push-Location $RustyfilesDir
    try {
        cargo test --workspace
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles cargo test --workspace failed" }

        if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
            cargo deny check
            if ($LASTEXITCODE -ne 0) { throw "rustyfiles cargo deny check failed" }
        } else {
            Write-Warning "cargo-deny is not installed; skipping 'cargo deny check'. Install with: cargo install cargo-deny"
        }

        cargo check --release --locked --target aarch64-pc-windows-msvc -p rf-app -p rf-dialog
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles ARM64 check failed" }
    } finally {
        Pop-Location
    }

    Write-Host "=== Running rustyfiles-prayer checks ($PrayerDir) ===" -ForegroundColor Cyan
    Push-Location $PrayerDir
    try {
        cargo test
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles-prayer cargo test failed" }

        cargo check --release --target aarch64-pc-windows-msvc
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles-prayer ARM64 check failed" }
    } finally {
        Pop-Location
    }

    Write-Host "All checks passed." -ForegroundColor Green
    exit 0
}

if (-not $SkipBuild) {
    Write-Host "=== Building rustyfiles (fast profile) ===" -ForegroundColor Cyan
    Push-Location $RustyfilesDir
    try {
        cargo build --profile fast -p rf-app --bin rustyfiles
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles build failed" }
    } finally {
        Pop-Location
    }

    Write-Host "=== Building rustyfiles-prayer (release) ===" -ForegroundColor Cyan
    Push-Location $PrayerDir
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "rustyfiles-prayer build failed" }
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path $RustyfilesExe)) {
    throw "Missing rustyfiles binary: $RustyfilesExe (run without -SkipBuild)"
}
if (-not (Test-Path $PrayerExe)) {
    throw "Missing rustyfiles-prayer binary: $PrayerExe (run without -SkipBuild)"
}

Stop-PrayerProcesses
New-Item -ItemType Directory -Path $WidgetsDir -Force | Out-Null
New-Item -ItemType Directory -Path $AddonVersionDir -Force | Out-Null
Copy-Item -Path $PrayerExe -Destination $InstalledPrayerExe -Force
$InstalledJson = '{"version":"0.1.0","exe":"rustyfiles-prayer.exe"}'
[System.IO.File]::WriteAllText($InstalledJsonPath, $InstalledJson, [System.Text.UTF8Encoding]::new($false))

if (-not (Test-Path $SettingsPath)) {
    @"
dock_enabled = true
dock_external_widgets = true
"@ | Set-Content -Path $SettingsPath -Encoding UTF8
    Write-Host "Seeded isolated settings: $SettingsPath" -ForegroundColor DarkGray
}

# Scoped to child processes only; does not mutate user/system environment variables.
$env:RUSTYFILES_CONFIG_DIR = $ProfileDir
$env:RUSTYFILES_MULTI_INSTANCE = "1"
$env:RUSTYFILES_LOOK = $LookPath
$env:RUSTYFILES_PRAYER_CONFIG = $PrayerConfig

Write-Host "Launching isolated rustyfiles Dock..." -ForegroundColor Cyan
Start-Process -FilePath $RustyfilesExe -ArgumentList "--dock" | Out-Null
Start-Sleep -Seconds 2

Write-Host "Launching staged rustyfiles-prayer (--lang $Lang)..." -ForegroundColor Cyan
Start-Process -FilePath $InstalledPrayerExe -ArgumentList "--lang", $Lang | Out-Null

Write-Host ""
Write-Host "Isolated E2E environment is running:" -ForegroundColor Green
Write-Host "  Profile dir:    $ProfileDir"
Write-Host "  Settings file:  $SettingsPath"
Write-Host "  Installed JSON: $InstalledJsonPath"
Write-Host "  Staged exe:     $InstalledPrayerExe"
Write-Host "  look.json:      $LookPath"
Write-Host "  Widget JSON:    $(Join-Path $WidgetsDir 'rustyfiles-prayer.json')"
Write-Host "  Prayer config:  $PrayerConfig"
Write-Host ""
Write-Host "Useful follow-up commands:" -ForegroundColor Cyan
Write-Host "  Open settings:  & '$InstalledPrayerExe' --settings"
Write-Host "  Stop add-on:    & '$InstalledPrayerExe' --quit"
Write-Host "  Cleanup all:    & '$PSCommandPath' -Cleanup"
