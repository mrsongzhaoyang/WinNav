. (Join-Path $PSScriptRoot "env.ps1")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] cargo not found. Run: powershell -File scripts\setup-path.ps1" -ForegroundColor Red
    exit 1
}

Write-Host "[WinNav] $(cargo --version)"
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root
& (Join-Path $root "node_modules\.bin\tauri.cmd") dev
