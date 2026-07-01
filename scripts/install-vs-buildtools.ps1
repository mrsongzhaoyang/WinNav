# 安装 Visual Studio Build Tools（仅 C++ 工具链，供 Rust/Tauri 使用）
# 需管理员权限；安装约 2～6 GB，耗时 10～30 分钟

$installer = "$env:TEMP\vs_BuildTools.exe"
if (-not (Test-Path $installer)) {
    Write-Host "正在下载 Visual Studio Build Tools..."
    Invoke-WebRequest -Uri "https://aka.ms/vs/17/release/vs_BuildTools.exe" -OutFile $installer -UseBasicParsing
}

Write-Host "开始安装（被动模式，请耐心等待）..."
$args = @(
    "--passive", "--wait", "--norestart",
    "--add", "Microsoft.VisualStudio.Workload.VCTools",
    "--includeRecommended"
)
Start-Process -FilePath $installer -ArgumentList $args -Wait -Verb RunAs
Write-Host "安装结束。请关闭并重新打开终端，然后执行: npm run tauri:dev"
