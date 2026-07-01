# Generate Tauri icons via official CLI (valid icon.ico)
$root = Split-Path $PSScriptRoot -Parent
$iconDir = Join-Path $root "src-tauri\icons"
$appIcon = Join-Path $root "src-tauri\app-icon.png"

New-Item -ItemType Directory -Force -Path $iconDir | Out-Null
Add-Type -AssemblyName System.Drawing

$size = 512
$bmp = New-Object System.Drawing.Bitmap $size, $size
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.Clear([System.Drawing.Color]::FromArgb(37, 99, 235))
$font = New-Object System.Drawing.Font("Segoe UI", 180, [System.Drawing.FontStyle]::Bold)
$brush = [System.Drawing.Brushes]::White
$text = "W"
$sz = $g.MeasureString($text, $font)
$g.DrawString($text, $font, $brush, ($size - $sz.Width) / 2, ($size - $sz.Height) / 2)
$bmp.Save($appIcon, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $font.Dispose()
Write-Host "Created $appIcon"

Set-Location $root
& npm exec -- tauri icon $appIcon
Write-Host "Tauri icons generated."
