# WinNav portable pack (U disk / extract and run)
param(
    [string]$OutRoot = "",
    [switch]$Zip,
    [switch]$BundleWebView2
)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path $PSScriptRoot -Parent
$Version = "1.0.0"

$TauriConf = Join-Path $ProjectRoot "src-tauri\tauri.conf.json"
if (Test-Path $TauriConf) {
    $conf = Get-Content $TauriConf -Raw
    if ($conf -match '"version"\s*:\s*"([^"]+)"') {
        $Version = $Matches[1]
    }
}

$ExeSrc = Join-Path $ProjectRoot "src-tauri\target\release\winnav.exe"
if (-not (Test-Path $ExeSrc)) {
    Write-Host "[ERROR] winnav.exe not found. Run: npm run tauri:build" -ForegroundColor Red
    exit 1
}

if ($BundleWebView2) {
    $runtimeDir = Join-Path $ProjectRoot "src-tauri\WebView2Runtime"
    $redistExe = Join-Path $ProjectRoot "src-tauri\redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
    if (-not (Test-Path (Join-Path $runtimeDir "msedgewebview2.exe"))) {
        if (-not (Test-Path $redistExe)) {
            & (Join-Path $PSScriptRoot "fetch-webview2.ps1") -Mode offline
        }
    }
}

$FolderName = "WinNav-v${Version}-x64-portable"
if ($OutRoot) {
    $Dest = Join-Path $OutRoot $FolderName
} else {
    $Dest = Join-Path $ProjectRoot "release-portable\$FolderName"
}

if (Test-Path $Dest) {
    Remove-Item $Dest -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Dest "icons") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Dest "backups") | Out-Null

Copy-Item $ExeSrc (Join-Path $Dest "WinNav.exe") -Force

$hasFixedRuntime = Test-Path (Join-Path $ProjectRoot "src-tauri\WebView2Runtime\msedgewebview2.exe")
$hasOfflineInstaller = Test-Path (Join-Path $ProjectRoot "src-tauri\redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe")

if ($hasFixedRuntime) {
    Copy-Item (Join-Path $ProjectRoot "src-tauri\WebView2Runtime") (Join-Path $Dest "WebView2Runtime") -Recurse -Force
    $BundleWebView2 = $true
}

if ($BundleWebView2 -and $hasOfflineInstaller -and -not $hasFixedRuntime) {
    $redistDest = Join-Path $Dest "redist"
    New-Item -ItemType Directory -Force -Path $redistDest | Out-Null
    Copy-Item (Join-Path $ProjectRoot "src-tauri\redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe") $redistDest -Force
}

if ($BundleWebView2) {
    @'
@echo off
chcp 65001 >nul
cd /d "%~dp0"
if exist "WebView2Runtime\msedgewebview2.exe" (
  set "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=%~dp0WebView2Runtime"
  goto launch
)
reg query "HKCU\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv >nul 2>&1
if %errorlevel%==0 goto launch
reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv >nul 2>&1
if %errorlevel%==0 goto launch
reg query "HKLM\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv >nul 2>&1
if %errorlevel%==0 goto launch
if exist "redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe" (
  echo Installing WebView2, please wait...
  "redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe" /silent /install
)
:launch
start "" "WinNav.exe" --portable
'@ | Set-Content -Path (Join-Path $Dest "Start-WinNav.bat") -Encoding ASCII

    @'
@echo off
chcp 65001 >nul
cd /d "%~dp0"
if exist "WebView2Runtime\msedgewebview2.exe" (
  set "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=%~dp0WebView2Runtime"
  goto launch
)
reg query "HKCU\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv >nul 2>&1
if %errorlevel%==0 goto launch
reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv >nul 2>&1
if %errorlevel%==0 goto launch
if exist "redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe" (
  echo Installing WebView2, please wait...
  "redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe" /silent /install
)
:launch
"WinNav.exe" --portable
'@ | Set-Content -Path (Join-Path $Dest "WinNav-portable.cmd") -Encoding ASCII
} else {
    @'
@echo off
chcp 65001 >nul
cd /d "%~dp0"
start "" "WinNav.exe" --portable
'@ | Set-Content -Path (Join-Path $Dest "Start-WinNav.bat") -Encoding ASCII

    @'
@echo off
chcp 65001 >nul
cd /d "%~dp0"
"WinNav.exe" --portable
'@ | Set-Content -Path (Join-Path $Dest "WinNav-portable.cmd") -Encoding ASCII
}

$Settings = @{
    theme          = "dark"
    viewMode       = "tile"
    sortMode       = "manual"
    autostart      = $false
    hotkey         = "Ctrl+Shift+W"
    launcherHotkey = "Alt+Space"
    backupDir      = $null
    portable       = $true
    profile        = "default"
    widgetMode     = $false
} | ConvertTo-Json -Depth 3
$Settings | Out-File -FilePath (Join-Path $Dest "settings.json") -Encoding utf8

$wv2Note = if ($hasFixedRuntime) {
    "WebView2: bundled fixed runtime (WebView2Runtime\), no install needed."
} elseif ($BundleWebView2) {
    "WebView2: offline installer in redist\; first launch auto-installs if missing."
} else {
    "WebView2: must be installed on target PC (use -BundleWebView2 when packing)."
}

$readme = @"
WinNav Portable v$Version
=========================

Start: double-click Start-WinNav.bat (recommended)

$wv2Note

Files in this folder:
  WinNav.exe      main program
  data.json       shortcuts (auto-created on first run)
  settings.json   settings (portable=true)
  icons\          icon cache
  backups\        backups
  WebView2Runtime\  (optional) bundled WebView2 fixed runtime
  redist\           (optional) WebView2 offline installer

Copy the whole folder to USB or another PC.
Windows 10/11 x64 required.
"@
$readme | Set-Content -Path (Join-Path $Dest "README-portable.txt") -Encoding UTF8

Write-Host ""
Write-Host "Portable folder:" -ForegroundColor Green
Write-Host "  $Dest"
if ($hasFixedRuntime) {
    Write-Host "  + WebView2 fixed runtime (bundled)" -ForegroundColor Cyan
} elseif ($BundleWebView2) {
    Write-Host "  + WebView2 offline installer (first-run install)" -ForegroundColor Cyan
}
Write-Host ""

if ($Zip) {
    $ZipPath = "$Dest.zip"
    if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
    Compress-Archive -Path $Dest -DestinationPath $ZipPath -Force
    Write-Host "Zip: $ZipPath" -ForegroundColor Green
}
