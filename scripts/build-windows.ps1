# Cloudreve Universal - Windows 构建脚本
# 支持 PowerShell 7+

param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [switch]$Debug,
    [switch]$SkipUI,
    [switch]$Portable,
    [switch]$Help
)

if ($Help) {
    Write-Host "Cloudreve Universal Windows 构建脚本"
    Write-Host "======================================"
    Write-Host "用法: .\scripts\build-windows.ps1 [选项]"
    Write-Host "  -Target    <target>  目标平台 (默认: x86_64-pc-windows-msvc)"
    Write-Host "  -Debug               调试构建"
    Write-Host "  -SkipUI              跳过前端构建"
    Write-Host "  -Portable            打包便携版"
    Write-Host "  -Help                显示帮助"
    exit 0
}

$RootDir = Split-Path -Parent $PSScriptRoot
$BuildMode = if ($Debug) { "debug" } else { "release" }

Write-Host "🚀 Cloudreve Universal Windows Builder" -ForegroundColor Cyan
Write-Host "📦 目标平台: $Target" -ForegroundColor Yellow
Write-Host "🔧 构建模式: $BuildMode" -ForegroundColor Yellow

# 检查依赖
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    Write-Host "❌ 未找到 npm，请安装 Node.js" -ForegroundColor Red
    exit 1
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "❌ 未找到 cargo，请安装 Rust" -ForegroundColor Red
    exit 1
}

if (-not (Get-Command cargo-tauri -ErrorAction SilentlyContinue)) {
    Write-Host "⚠️  未找到 cargo-tauri，尝试安装..." -ForegroundColor Yellow
    cargo install tauri-cli
}

# 构建前端 UI
if (-not $SkipUI) {
    Write-Host "📱 构建前端 UI..." -ForegroundColor Cyan
    Set-Location "$RootDir\apps\desktop\ui"
    npm install
    npm run build
    Write-Host "✅ 前端 UI 构建完成" -ForegroundColor Green
}

# 构建桌面端
Write-Host "💻 构建桌面端..." -ForegroundColor Cyan
Set-Location "$RootDir\apps\desktop\src-tauri"

if ($Debug) {
    cargo tauri build --target $Target --debug
} else {
    cargo tauri build --target $Target
}

Write-Host "✅ 桌面端构建完成" -ForegroundColor Green

# 查找构建产物
$ExePath = "$RootDir\target\$Target\$BuildMode\cloudreve-desktop.exe"
$BundleDir = "$RootDir\target\$Target\$BuildMode\bundle"

if (Test-Path "$BundleDir\nsis") {
    $NsisInstaller = Get-ChildItem "$BundleDir\nsis\*.exe" | Select-Object -First 1
    if ($NsisInstaller) {
        Write-Host "📦 NSIS 安装包: $($NsisInstaller.FullName)" -ForegroundColor Green
    }
}

if (Test-Path "$BundleDir\msi") {
    $MsiInstaller = Get-ChildItem "$BundleDir\msi\*.msi" | Select-Object -First 1
    if ($MsiInstaller) {
        Write-Host "📦 MSI 安装包: $($MsiInstaller.FullName)" -ForegroundColor Green
    }
}

# 打包便携版
if ($Portable -or $env:CLOUDREVE_PORTABLE) {
    Write-Host "📦 打包便携版..." -ForegroundColor Cyan
    $PortableDir = "$RootDir\target\$Target\$BuildMode\cloudreve-portable"
    New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null
    
    if (Test-Path $ExePath) {
        Copy-Item $ExePath "$PortableDir\cloudreve.exe"
    }
    
    New-Item -ItemType Directory -Force -Path "$PortableDir\portable_data" | Out-Null
    
    $ZipPath = "$RootDir\target\$Target\$BuildMode\cloudreve-portable-windows.zip"
    Compress-Archive -Path "$PortableDir\*" -DestinationPath $ZipPath -Force
    
    Write-Host "📦 便携版 ZIP: $ZipPath" -ForegroundColor Green
}

Write-Host ""
Write-Host "🎉 构建成功！" -ForegroundColor Green

# 构建 Android（如果安装了 Android SDK）
$AndroidSdk = $env:ANDROID_SDK_ROOT -or $env:ANDROID_HOME
if ($AndroidSdk -and (Test-Path "$AndroidSdk")) {
    Write-Host ""
    Write-Host "📱 检测到 Android SDK，尝试构建 Android 版本..." -ForegroundColor Cyan
    Set-Location "$RootDir\apps\android\src-tauri"
    
    try {
        cargo tauri android build
        $ApkPath = "$RootDir\apps\android\src-tauri\gen\android\app\build\outputs\apk\universal\release\app-universal-release-unsigned.apk"
        if (Test-Path $ApkPath) {
            Write-Host "📦 Android APK: $ApkPath" -ForegroundColor Green
        }
    } catch {
        Write-Host "⚠️  Android 构建失败（可能需要配置 Android SDK）" -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "💡 提示: 使用 -Portable 参数打包便携版" -ForegroundColor Cyan
