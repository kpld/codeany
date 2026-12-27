# CodeAny

[English](README.md) · **简体中文**

一个本地优先的桌面应用，用于在多个项目与设备间统一使用各种编程智能体。
支持在同一个工作区运行 Claude Code、Codex、Gemini、OpenCode、Pi、OMP、Kimi、Cursor 等智能体。

**[下载最新 Release（全 6 平台）](https://github.com/kpld/codeany/releases/latest)** · [全部版本](https://github.com/kpld/codeany/releases) · [上游官网](https://codeany.ai)

> **Fork 说明（`kpld/codeany`）**：本仓库持续维护 **macOS（x86_64 / arm64）**、**Windows（x64 / arm64）**、**Linux（x86_64 / arm64）** 全 6 平台预编译包，并包含性能优化、系统托盘、纯 UI 自定义提供商等增强补丁。
>
> **macOS 未签名提示**：fork 包使用 ad-hoc 签名。首次打开请在「应用程序」中右键 `CodeAny.app` → **打开**，或在终端执行：
> ```bash
> sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
> ```

## 本 Fork 主要增强

- **史诗级省电优化：回复期间 CPU 直降 ~96%**（`fork-0.1.53` / `fork-0.1.54`）：
  - 在 **macOS 12.7.6（Intel，4 GB 内存）**实测，开启「设置 → 性能与内存 → 减少动画效果」（省电模式默认开启）后，回复期间 `codeany` CPU 从 **`95.8%–98.6%` → `2.8%–3.8%`**，`WindowServer` 从 **`21.2%–22.1%` → `1.8%`**，内存仅 `74 MB`。
  - `fork-0.1.54` 新增全 App 唯一的 **`1.67 Hz`（`600ms`）按需心跳定时器**，闲置时零重绘，运行中保留轻量步进旋转 / `...` / 圆点呼吸动态感。
- **纯 UI 零手动配置自定义模型提供商**：为 **Codex / Claude Code / OpenCode / Pi / OMP / Hermes / OpenClaw** 支持纯 UI 配置（内置智谱 GLM / 小米 MiMo / DeepSeek 预设），自动隔离配置目录或注入环境变量。
- **模型选择器左侧直显智能体名称**：拓宽左侧栏至 `88px`，图标下方居中截断显示名称 + 悬停完整 Tooltip，轻松区分复刻的智能体（如 `Claude-GLM`、`OpenCode-GLM`）。
- **跨平台系统托盘**：引入 `tray-icon 0.28`（Linux 走 `ksni`，无 GTK 依赖）及 `QuitMode::Explicit`，支持右键菜单与双击唤醒，关闭主窗口可常驻后台。
- **Windows 细节修复**：通过 `kpld/agl` 和上游 PR #10 补齐所有子进程 `CREATE_NO_WINDOW`，彻底消除黑窗闪屏；缺少 `winget` 时自动回退 `npm.cmd install -g`。
- **macOS `⌘H` 隐藏到后台**：在 `CodeAny` 应用菜单补齐「隐藏 CodeAny」并绑定 `cmd-h`。
- **可配置对话区与输入框宽度预设**（上游 PR #14）& **Rust `1.101.0` + `trim-paths = "object"`**（自动擦除发布包中的本机路径和用户名）。

![CodeAny desktop workspace with project conversations and an agent chat](assets/screenshots/desktop-light.webp)

## 平台安装包说明

在 [Releases 页面](https://github.com/kpld/codeany/releases/latest) 按平台下载：

- **macOS**：`CodeAny_<version>_x86_64.dmg`（Intel）、`CodeAny_<version>_arm64.dmg`（Apple Silicon）
- **Windows**：`CodeAny_<version>_x64_setup.exe` / `.zip`、`CodeAny_<version>_arm64_setup.exe` / `.zip`
- **Linux**：`codeany_<version>_amd64.deb` / `.tar.gz`、`codeany_<version>_arm64.deb` / `.tar.gz`

## 常用快捷键

| 快捷键 | 功能 |
| --- | --- |
| `⌘E` / `Ctrl+E` | 切换 Agent / 编辑器窗口 |
| `⌘N` / `Ctrl+N` | 新建对话 |
| `⌘K` / `Ctrl+K` | 搜索面板 |
| `⌘T` / `Ctrl+T` | 新建标签页 |
| `⌥⌘T` | 打开侧边 Surface 面板 |
| `⌘,` / `Ctrl+,` | 打开设置 |
| `⌘H`（macOS） | 隐藏 CodeAny 到后台 |
| `⌘B` / `Ctrl+B` | 切换文件树 |
| `⌘J` / ``Ctrl+` `` | 切换终端 |

## 依赖仓库（全部独立维护）

- [kpld/agl](https://github.com/kpld/agl)（Agent 会话协议层）
- [kpld/nex](https://github.com/kpld/nex)（多设备中继与通信）
- [kpld/agc](https://github.com/kpld/agc)（多智能体群聊编排）
- [kpld/imc](https://github.com/kpld/imc)（微信 / Telegram 本地 Go sidecar）

本地开发时可在仓库旁 clone 上述仓库，并将 `.cargo/config.local.example.toml` 复制为 `.cargo/config.toml`（已加入 `.gitignore`，不影响 GitHub Actions CI）。

## 许可协议

[MIT](LICENSE) © 2026 ThinkAny, LLC.
