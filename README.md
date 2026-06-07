# Cursor Traffic Light

Windows 悬浮交通灯，显示 Cursor Agent 当前状态。

## 灯态说明

### 基础状态

| 灯态 | 含义 |
|------|------|
| 全暗 | 空闲 / Cursor 未运行 / 超时 |
| 绿灯常亮 | 本轮任务完成，可以验收 |
| 红灯闪 15s 后常亮 | 需要你手动确认（命令 / MCP 授权） |

### Agent 工作中

Agent 工作时不再只用「黄灯常亮」，而是按阶段显示不同灯效（鼠标悬停可看具体说明）：

| 阶段 | 灯效 | 含义 |
|------|------|------|
| 思考 | 黄 ↔ 绿 交替 | AI 正在思考 |
| 生成 | 黄灯快闪 | AI 正在生成回复 |
| 调用工具 | 红 ↔ 绿 交替 | 正在调用工具（读文件、写代码、Shell 等） |

### 启动特效

交通灯**窗口出现**时（Cursor 启动自动弹出，或托盘手动显示），会先播放 **15 秒**红 → 黄 → 绿连贯跑马灯，再进入正常状态。

---

## 下载

**[GitHub Releases](https://github.com/guohaolian/cursor-trafficlight/releases/latest)**

下载 `CursorTrafficLight-v0.1.0-win64.zip` 并解压，得到：

## 普通用户（不用装 Node / Rust / npm）

解压后包含 **两个东西**：

```
CursorTrafficLight/
├── Cursor Traffic Light.exe    # 交通灯程序
└── hooks/
    └── install.ps1             # 一键配置 Cursor
```

### 第一次使用（3 步）

**1. 安装 Cursor 钩子（只需一次）**

右键 `hooks\install.ps1` → **使用 PowerShell 运行**

或在 PowerShell 里：

```powershell
cd 你解压的目录\hooks
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

看到 `Hooks installed` 即成功。

**2. 重启 Cursor**

完全退出 Cursor 再打开，Hooks 才会生效。

**3. 运行交通灯**

双击 `Cursor Traffic Light.exe`（可放到桌面任意位置）。

打开 Cursor 后，角落会出现交通灯；托盘图标可显示/隐藏。

### 日常使用

- 开机后先打开 **Cursor**，交通灯会自动出现
- 不用每次跑 `install.ps1`（除非重装系统或换电脑）
- 黄 / 绿 / 红及工作中子状态由 Cursor Agent 自动驱动，无需手动操作

### 想看到红灯（手动确认）

Cursor 设置 → **Agents** → **Run Mode** → 选 **Allowlist**，并清空白名单。  
Agent 执行需批准的命令时会弹确认框，交通灯变红。

### 常见问题

| 现象 | 处理 |
|------|------|
| 灯一直不亮 | 重新运行 `install.ps1`，重启 Cursor |
| 只有托盘没有灯 | 左键托盘图标显示窗口 |
| 换电脑 | 拷贝 exe + 再运行一次 `install.ps1` |
| 更新后子状态不对 | 重新运行 `install.ps1`，重启 Cursor |

---

<!-- ## 开发者

### 环境

- Node.js 18+
- Rust + [Tauri 前置依赖](https://tauri.app/start/prerequisites/)
- Visual Studio C++ Build Tools（Windows 打包用）

### 本地开发

```powershell
cd E:\cursor_trafficlight_win
npm install
npm run hooks:install
npm run tauri:dev
```

`tauri:dev` 默认不监听 Rust 文件变更（避免与 Cursor 同时打开本项目时反复重编译）。改 Rust 代码时用：

```powershell
npm run tauri:dev:watch
```

### 打包分发

```powershell
npm run tauri:build
```

产物：

- 安装包：`src-tauri\target\release\bundle\msi\`
- NSIS 安装包：`src-tauri\target\release\bundle\nsis\`
- 单文件 exe：`src-tauri\target\release\cursor-trafficlight.exe`

若只需 exe、不需要安装包：

```powershell
npm run build:exe
```

#### 打包失败：`timeout: global`（无法下载 WiX）

Tauri 打 MSI 时会从 GitHub 下载 WiX Toolset。国内网络或代理环境下常超时。

**办法 1（推荐）**：先安装 WiX 再打包：

```powershell
npm run build:wix
npm run tauri:build
```

**办法 2**：浏览器下载 [wix314-binaries.zip](https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip)，解压到：

```
%LOCALAPPDATA%\tauri\WixTools314\
```

（目录里应有 `candle.exe`）

或指定 zip 路径：

```powershell
powershell -ExecutionPolicy Bypass -File scripts/install-wix.ps1 -ZipPath C:\Downloads\wix314-binaries.zip
```

**办法 3**：使用 GitHub 镜像环境变量后重试：

```powershell
$env:TAURI_BUNDLER_TOOLS_GITHUB_MIRROR = "https://ghfast.top/"
npm run tauri:build
```

**发布到 GitHub Release：**

```powershell
npm run tauri:build
npm run pack:release
# 上传 release\CursorTrafficLight-v0.1.0-win64.zip 到 GitHub Releases
```

详细步骤见 [GITHUB_UPLOAD.md](GITHUB_UPLOAD.md)。

---

## 技术说明

- 状态文件：`%USERPROFILE%\.cursor\trafficlight\state.json`
- Hook 脚本：`%USERPROFILE%\.cursor\hooks\trafficlight\`
- Hook 配置：`%USERPROFILE%\.cursor\hooks.json`

Hooks 使用 **PowerShell**，普通用户无需安装 Node.js。 -->
