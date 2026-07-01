param([Parameter(ValueFromRemainingArguments = $true)] [string[]] $Args)

. (Join-Path $PSScriptRoot "env.ps1")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] cargo not found. Run: powershell -File scripts\setup-path.ps1" -ForegroundColor Red
    Write-Host "  Then restart terminal, or use: npm run tauri:dev"
    exit 1
}

$root = Split-Path $PSScriptRoot -Parent
$tauri = Join-Path $root "node_modules\.bin\tauri.cmd"
if (-not (Test-Path $tauri)) {
    Write-Host "[ERROR] Run npm install first" -ForegroundColor Red
    exit 1
}

Set-Location $root
& $tauri @Args
