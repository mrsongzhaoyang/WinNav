# Download / extract WebView2 for portable bundle
param(
    [ValidateSet("offline", "fixed")]
    [string]$Mode = "offline",
    [string]$CabPath = ""
)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path $PSScriptRoot -Parent
$RedistDir = Join-Path $ProjectRoot "src-tauri\redist"
$RuntimeDir = Join-Path $ProjectRoot "src-tauri\WebView2Runtime"
New-Item -ItemType Directory -Force -Path $RedistDir | Out-Null

function Test-WebView2Installed {
    $guid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    foreach ($root in @("HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$guid",
                       "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid",
                       "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid")) {
        if (Test-Path $root) {
            $pv = (Get-ItemProperty $root -ErrorAction SilentlyContinue).pv
            if ($pv) { return $true }
        }
    }
    return $false
}

if ($Mode -eq "offline") {
    $dest = Join-Path $RedistDir "MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
    if (-not (Test-Path $dest)) {
        Write-Host "Downloading WebView2 offline installer (~190MB, official Microsoft)..." -ForegroundColor Cyan
        Invoke-WebRequest -Uri "https://go.microsoft.com/fwlink/?linkid=2124701" -OutFile $dest -UseBasicParsing
    }
    Write-Host "Saved: $dest" -ForegroundColor Green
    if (-not (Test-WebView2Installed)) {
        Write-Host "Installing WebView2 for this machine (silent)..." -ForegroundColor Cyan
        Start-Process -FilePath $dest -ArgumentList "/silent", "/install" -Wait
    }
    exit 0
}

# fixed: extract cab -> WebView2Runtime/
if ($CabPath) {
    if (-not (Test-Path $CabPath)) {
        Write-Host "[ERROR] CAB not found: $CabPath" -ForegroundColor Red
        exit 1
    }
} else {
    $cache = Join-Path $RedistDir "Microsoft.WebView2.FixedVersionRuntime.x64.cab"
    if (-not (Test-Path $cache)) {
        Write-Host "[ERROR] Fixed runtime CAB missing." -ForegroundColor Red
        Write-Host ""
        Write-Host "Download x64 Fixed Version from:" -ForegroundColor Yellow
        Write-Host "  https://developer.microsoft.com/microsoft-edge/webview2/"
        Write-Host ""
        Write-Host "Then run:" -ForegroundColor Yellow
        Write-Host "  .\scripts\fetch-webview2.ps1 -Mode fixed -CabPath `"D:\path\to\....x64.cab`""
        exit 1
    }
    $CabPath = $cache
}

$tmp = Join-Path $env:TEMP "winnav-wv2-expand"
if (Test-Path $tmp) { Remove-Item $tmp -Recurse -Force }
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

Write-Host "Expanding CAB (may take a minute)..." -ForegroundColor Cyan
cmd /c "expand `"$CabPath`" -F:* `"$tmp`"" | Out-Null

$edge = Get-ChildItem $tmp -Recurse -Filter "msedgewebview2.exe" | Select-Object -First 1
if (-not $edge) {
    Write-Host "[ERROR] msedgewebview2.exe not found in CAB" -ForegroundColor Red
    exit 1
}

$srcFolder = $edge.Directory.FullName
if (Test-Path $RuntimeDir) { Remove-Item $RuntimeDir -Recurse -Force }
Copy-Item $srcFolder $RuntimeDir -Recurse -Force
Remove-Item $tmp -Recurse -Force

Write-Host "Fixed runtime ready: $RuntimeDir" -ForegroundColor Green
