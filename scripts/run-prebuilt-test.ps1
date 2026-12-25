<#
.SYNOPSIS
    Launches pre-built rustyfiles.exe (dock-widget-ipc) and rustyfiles-prayer.exe
    together in an isolated test profile without touching your real settings.

.DESCRIPTION
    Extract the downloaded artifact zip to any folder and run:
      .\run-prebuilt-test.ps1
      .\run-prebuilt-test.ps1 -Lang ar
      .\run-prebuilt-test.ps1 -WithApp
      .\run-prebuilt-test.ps1 -Cleanup
#>
[CmdletBinding()]
param(
    [string]$ProfileDir = (Join-Path $env:TEMP "rf-widget-test"),
    [ValidateSet("en", "ar")]
    [string]$Lang = "en",
    [switch]$WithApp,
    [switch]$Cleanup
)

$ErrorActionPreference = "Stop"
$RustyfilesExe = Join-Path $PSScriptRoot "rustyfiles.exe"
$PrayerExe = Join-Path $PSScriptRoot "rustyfiles-prayer.exe"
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

if (-not (Test-Path $RustyfilesExe)) {
    throw "Missing rustyfiles.exe beside this script: $RustyfilesExe"
}
if (-not (Test-Path $PrayerExe)) {
    throw "Missing rustyfiles-prayer.exe beside this script: $PrayerExe"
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

# Scoped to child processes only; never mutates user/system environment variables.
$env:RUSTYFILES_CONFIG_DIR = $ProfileDir
$env:RUSTYFILES_MULTI_INSTANCE = "1"
$env:RUSTYFILES_LOOK = $LookPath
$env:RUSTYFILES_PRAYER_CONFIG = $PrayerConfig

Write-Host "Launching isolated rustyfiles Dock..." -ForegroundColor Cyan
Start-Process -FilePath $RustyfilesExe -ArgumentList "--dock" | Out-Null
if ($WithApp) {
    Write-Host "Launching isolated rustyfiles main window..." -ForegroundColor Cyan
    Start-Process -FilePath $RustyfilesExe | Out-Null
}
Start-Sleep -Seconds 2

Write-Host "Launching staged rustyfiles-prayer (--lang $Lang)..." -ForegroundColor Cyan
Start-Process -FilePath $InstalledPrayerExe -ArgumentList "--lang", $Lang | Out-Null

Write-Host ""
Write-Host "Isolated pre-built test environment is running:" -ForegroundColor Green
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
