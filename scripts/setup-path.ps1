# 将 Rust cargo 永久加入用户 PATH（只需运行一次）
$cargoBin = "$env:USERPROFILE\.cargo\bin"
if (-not (Test-Path "$cargoBin\cargo.exe")) {
    Write-Host "未找到 Rust，请先访问 https://rustup.rs/ 安装" -ForegroundColor Red
    exit 1
}
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$cargoBin*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$cargoBin", "User")
    Write-Host "已添加 $cargoBin 到用户 PATH"
} else {
    Write-Host "cargo 已在用户 PATH 中"
}
Write-Host "请关闭并重新打开终端，然后运行: npm run tauri:dev"
