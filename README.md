# Cloudreve Universal Client

🚀 **Cloudreve 网盘跨平台客户端** — 支持 Windows 7-11（安装版/便携版）与 Android 7-16，完整功能、极速传输、智能备份、极限优化。

---

## ✨ 核心特性

### 多平台支持
- **Windows 7 / 8 / 8.1 / 10 / 11** — 安装版（NSIS/MSI）+ 便携版（免安装，不写注册表）
- **Android 7.0 ~ 16** — 侧载 APK，支持从系统分享菜单接收文件
- **Linux / macOS** — 可通过源码编译（Tauri 2 原生支持）

### 智能连接
- **多服务器管理**：用户可自定义添加无限个 Cloudreve 服务器地址
- **自动 Ping 选路**：启动时并行探测所有服务器延迟，自动选择最优节点
- **传输中故障切换**：传输过程中服务器异常时自动切换至备用节点
- **周期重测**：后台定时重新测速，确保始终使用最优线路

### 文件传输（极限优化）
- **分片上传/下载**：支持断点续传，网络中断后自动恢复
- **秒传**：基于 SHA-1 哈希，服务器已存在文件时瞬间完成
- **并行传输**：多线程下载/上传，充分利用带宽
- **队列管理**：传输中心实时显示进度、速度、预计剩余时间
- **后台传输**：Android 后台服务持续下载，支持通知栏进度

### 智能备份（网盘普遍功能）
- **文件夹同步**：选定本地文件夹自动同步到网盘指定目录
- **双向同步**：支持本地→网盘、网盘→本地、双向三种模式
- **增量备份**：仅上传/下载变更文件，节省带宽和时间
- **定时备份**：可设置定时任务（每小时/每天/每周）
- **版本保留**：保留历史版本，防止误覆盖
- **排除规则**：支持 glob 模式排除文件（如 `*.tmp`, `node_modules/`）

### 账号与加密
- **多账号切换**：支持保存多个 Cloudreve 账号，一键切换
- **加密存储**：账号密码使用 AES-256-GCM + Argon2id 主密码加密
- **自动登录**：启动时自动登录上次账号
- **会话保活**：自动刷新 Token，避免频繁重新登录

### 本地操作优化
- **拖拽上传**：桌面端直接拖拽文件到窗口上传
- **内联重命名**：文件列表内直接重命名
- **系统关联打开**：双击文件用系统默认程序打开
- **本地缩略图缓存**：图片/视频缩略图本地缓存，二次浏览秒开
- **全局快捷键**：Ctrl+Shift+U 快速上传、Ctrl+Shift+D 快速下载
- **虚拟滚动**：万级文件列表不卡顿

### 界面
- **网格/列表双视图**：文件浏览支持两种模式切换
- **暗黑/明亮主题**：跟随系统或手动切换
- **响应式布局**：自适应窗口大小
- **底部传输栏**：实时显示当前传输速度和进度

---

## 🛠 技术栈

| 层级 | 技术 |
|------|------|
| 核心库 | Rust（cloudreve-core） |
| 桌面端 | Tauri 2 + Svelte 5 + TypeScript |
| Android 端 | Tauri 2 Mobile（共享前端代码） |
| 加密 | Argon2id + AES-256-GCM |
| 数据库 | SQLite（rusqlite bundled） |
| 网络 | reqwest 0.12（rustls-tls） |
| 构建 | GitHub Actions（CI/CD） |

---

## 💻 系统要求

### Windows
- Windows 7 SP1+（x86_64）
- Windows 8 / 8.1
- Windows 10 / 11
- 需要安装 **Edge WebView2 Runtime**（Win7/8/8.1 需手动安装，Win10/11 已内置）

### Android
- Android 7.0+（API 24+）
- 建议 4GB+ RAM
- 存储权限（用于文件下载/上传）
- 网络权限

### Linux（源码编译）
- glibc 2.31+
- WebKit2GTK 4.0+
- libayatana-appindicator3-1

---

## 📦 安装

### Windows 安装版
下载 `Cloudreve_0.2.0_x64-setup.exe`，双击安装，自动创建桌面快捷方式。

### Windows 便携版
下载 `cloudreve-portable-0.2.0-windows-x86_64.zip`，解压到任意目录，双击 `cloudreve.exe` 即可运行，不写注册表，配置存于 `portable_data/` 目录。

### Android
下载 `app-universal-release.apk`，侧载安装。首次打开授予存储权限。

---

## 🚀 开发

### 环境准备
```bash
# 1. 安装 Rust（1.75+）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. 安装 Node.js（20+）
# 3. 安装 Tauri CLI
cargo install tauri-cli

# 4. 安装 Android 工具（如需构建 Android）
# 参见 https://v2.tauri.app/start/prerequisites/#android
```

### 构建桌面端
```bash
# 开发模式
cd apps/desktop/ui && npm install
cd ../src-tauri && cargo tauri dev

# 发布构建（Windows 安装版）
cargo tauri build --target x86_64-pc-windows-msvc

# 发布构建（便携版）
# 便携版 = 安装版，只是不运行安装程序，直接运行 exe
# 配置通过 portable_data/ 目录判断
```

### 构建 Android
```bash
cd apps/android/src-tauri
cargo tauri android build
# APK 输出在 src-tauri/gen/android/app/build/outputs/apk/universal/release/
```

---

## 📄 开源协议

MIT License
