# CC_tools — 智能云服务器运维管理桌面工具

基于 **Tauri 2.x + React 18 + TypeScript + Rust** 构建的全能型服务器管理桌面应用，替代传统 SSH 客户端，内置 MCP 协议与智能运维技能系统，是你的云服务器上的 **AI 运维机器人**。

---

## ✨ 特性一览

| 模块 | 能力 |
|------|------|
| **SSH 终端** | 多会话管理，密码/密钥/Agent 三种认证，xterm.js 终端仿真 |
| **SFTP 文件管理** | 文件浏览、上传、下载、删除、重命名、新建目录 |
| **MCP 协议** | 完整 JSON-RPC 2.0 实现，9 个运维工具对外暴露 |
| **日志分析** | 智能分析错误/警告/致命日志，自动归类与建议 |
| **健康巡检** | CPU/内存/磁盘/网络/进程全面体检，full/basic/custom 三种模式 |
| **内存泄漏排查** | 多采样点趋势分析，自动判定泄漏风险 |
| **链路耗时分析** | 响应时间统计，慢查询定位，OOM/连接池耗尽检测 |
| **压测优化建议** | 系统限制检查，数据库连接池分析，8 条通用优化方案 |
| **自动部署** | 配置化管理，排除模式，部署前后命令，本地 tar 打包 |
| **地址记忆** | 本地路径自动记录，下拉快速选择 |

---

## 🏗️ 技术架构

```
src-tauri/ (Rust 后端)
├── ssh/          # SSH + SFTP (ssh2 crate)
├── mcp/          # MCP 协议实现 (JSON-RPC 2.0)
├── skills/       # 5 大智能运维技能
├── deploy/       # 自动部署模型
└── storage/      # 配置持久化 (JSON)

src/ (React 前端)
├── components/
│   ├── Layout/       # 侧边栏导航
│   ├── Dashboard/    # 控制台看板
│   ├── SSH/          # 终端 + 连接管理
│   ├── SFTP/         # 文件浏览器
│   ├── Skills/       # 技能执行面板
│   ├── MCP/          # MCP 交互面板
│   └── Deploy/       # 部署配置管理
├── stores/           # Zustand 状态管理
├── types/            # TypeScript 类型
└── styles/           # Tokyo Night 暗色主题
```

---

## 🚀 本地部署完整流程

### 核心概念（重要！）

**CC_tools 是桌面应用，不是网页。** `dist/` 里的前端文件在编译时被嵌入 exe 二进制中，用户双击 exe 即可运行，**不需要启动任何服务器、Vite、Node.js**。`vite` / `npm run dev` 只在开发时使用。

```
开发时:  Vite 服务器 (localhost:1420) ──→ 浏览器预览
生产时:  dist/ 文件嵌入 exe ──→ 双击 exe 即可运行 ✅
```

### 第一步：环境准备

**必需：Rust 工具链**

```powershell
# 安装 Rust（如已安装则跳过）
# 访问 https://rustup.rs 下载安装器，或执行：
winget install Rustlang.Rustup
# 安装后重启终端，验证：
rustc --version   # 应显示 >= 1.80
cargo --version
```

**可选：Node.js（仅修改前端代码时需要，不改代码无需安装）**

```powershell
winget install OpenJS.NodeJS.LTS
node --version    # 应显示 >= 18.0
npm --version
```

### 第二步：构建前端（仅一次/修改代码后）

```powershell
cd CC_tools
npm install
npm run build
# 产物在 dist/ 目录下
```

> 如果前端代码未修改，`dist/` 目录已有构建产物，可跳过此步。

### 第三步：编译 Rust 后端

```powershell
cd src-tauri
cargo build --release
# 耗时约 2~5 分钟（首次），后续增量编译约 1 分钟
```

### 第四步：运行

```powershell
# 双击运行
.\src-tauri\target\release\cc-tools.exe

# 或命令行启动
Start-Process ".\src-tauri\target\release\cc-tools.exe"
```

> 产物是 **独立可执行文件**，无需安装任何运行时，直接拷贝到任何 Windows 电脑即可运行。

### 一键开发模式（推荐开发时使用）

```bash
npm run tauri dev
# 自动启动前端 dev server + 编译 Rust + 打开窗口
# 支持热更新：改前端代码实时刷新，改 Rust 代码自动重编译
```

### 常见问题排查

| 现象 | 原因 | 解决 |
|------|------|------|
| `cargo: command not found` | Rust 未安装或未加入 PATH | 安装 Rust，重启终端 |
| `npm: command not found` | Node.js 未安装 | `winget install OpenJS.NodeJS.LTS` |
| `tauri.conf.json` 解析失败 | 配置中 `plugins.fs`/`store` 写了 `{}` | 已修复，确保 config 中不写空对象 |
| 窗口打开后白屏 | `dist/` 目录不存在或为空 | 先执行 `npm run build` |
| panicked at PluginInitialization | `capabilities/` 目录缺失或配置错误 | 确保 `src-tauri/capabilities/default.json` 存在 |
| exe 闪退 | 缺少 WebView2 运行时 | 安装 [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) |

---

### 构建生产版本

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/`。

---

## 📖 使用指南

### SSH 连接

1. 点击左侧导航 **SSH 终端**
2. 点击 **+** 添加服务器连接
3. 填写主机地址、端口、用户名、密码
4. 点击 **保存并连接**，自动打开终端

### 智能技能

1. 先确保已连接到目标服务器
2. 进入 **智能技能** 页面
3. 选择技能（如"系统健康度巡检"）
4. 填写必要参数（或使用默认值）
5. 点击 **运行技能**，查看分析结果

### MCP 服务

1. 进入 **MCP 服务** 页面
2. 点击 **初始化 MCP** 注册服务
3. 选择工具并填写参数执行
4. 也可以直接在 JSON-RPC 输入框发送原始请求

### 自动部署

1. 进入 **自动部署** 页面
2. 新建部署配置：指定本地项目路径和目标服务器路径
3. 设置排除模式（如 node_modules, .git）
4. 配置部署前/后命令（如启停服务）
5. 本地路径会自动记忆，下次下拉选择

### 打包上传

```bash
npm run deploy -- --local D:/projects/my-app --remote /opt/my-app
```

---

## 🔧 配置说明

所有配置自动保存在 `%APPDATA%/cc_tools/config.json`（Windows）或 `~/.config/cc_tools/config.json`（Linux/macOS），无需手动编辑。

| 配置项 | 说明 |
|--------|------|
| connections | 已保存的 SSH 连接列表 |
| deploy_configs | 部署配置列表 |
| remembered_paths | 记忆的本地路径（最多 20 条） |
| settings.theme | 主题（dark/light/system） |
| settings.terminal_font_size | 终端字体大小 |
| settings.default_port | 默认 SSH 端口 |
| settings.auto_reconnect | 断线自动重连 |

---

## 🧠 MCP 工具列表

| 工具名 | 功能 |
|--------|------|
| `ssh_exec` | 远程执行命令 |
| `log_analysis` | 日志模式分析 |
| `health_check` | 系统健康度巡检 |
| `memory_diagnosis` | 内存泄漏排查 |
| `trace_analysis` | 链路耗时分析 |
| `stress_test_advice` | 压测优化建议 |
| `sftp_list` | 列出远程文件 |
| `sftp_read` | 读取远程文件 |
| `system_info` | 系统基本信息 |

---

## 📁 项目结构

```
CC_tools/
├── src/                    # React 前端
│   ├── App.tsx             # 路由配置
│   ├── main.tsx            # 入口
│   ├── components/         # 页面组件
│   ├── stores/             # 状态管理
│   ├── types/              # 类型定义
│   └── styles/             # 全局样式
├── src-tauri/              # Rust 后端
│   ├── src/
│   │   ├── lib.rs          # Tauri 命令注册
│   │   ├── main.rs         # 程序入口
│   │   ├── ssh/            # SSH/SFTP
│   │   ├── mcp/            # MCP 协议
│   │   ├── skills/         # 智能技能
│   │   ├── deploy/         # 自动部署
│   │   └── storage/        # 配置存储
│   ├── Cargo.toml
│   └── tauri.conf.json
├── scripts/
│   └── deploy.js           # 部署打包脚本
├── package.json
├── vite.config.ts
└── tsconfig.json
```

---

## 🛠️ 技术栈

- **桌面框架**: Tauri 2.x
- **后端语言**: Rust (ssh2, tokio, serde, chrono, uuid)
- **前端框架**: React 18 + TypeScript
- **终端**: xterm.js + addon-fit + addon-web-links
- **状态管理**: Zustand 5
- **图标**: Lucide React
- **图表**: Recharts
- **路由**: React Router v6
- **主题**: Tokyo Night 暗色主题

---

## 📄 License

MIT
