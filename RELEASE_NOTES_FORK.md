## CodeAny Fork Release（基于上游 `v0.1.51`）

### 新增功能与体验改进
- **模型选择器左侧显示智能体名称**：将左侧边栏宽度从 `56px` 扩至 `88px`（外框同步 `700px → 732px`），每个智能体改为图标下方居中单行截断显示名称，悬停显示完整名称 Tooltip，方便区分复刻的智能体（如 `Claude-GLM`、`OpenCode-GLM` 等）。
- **跨平台系统托盘图标**：引入 `tray-icon 0.28`（Linux 使用 `ksni`，无 GTK 依赖）及 `QuitMode::Explicit`；Windows 右键弹菜单（「显示 CodeAny」/「完全退出 CodeAny」），左键双击回到前台，关闭主窗口且开启后台运行时保持托盘常驻。
- **纯 UI 零手动配置自定义模型提供商**：为 **Codex / Claude Code / OpenCode / Pi / OMP / Hermes / OpenClaw** 支持纯 UI 配置自定义提供商（内置智谱 GLM / 小米 MiMo / DeepSeek 预设）并自动隔离配置目录或注入环境变量（如 `CLAUDE_CONFIG_DIR`、`OPENCODE_CONFIG`、`PI_CODING_AGENT_DIR`、`OPENCLAW_HOME` 等）。
- **可配置对话内容区与输入框宽度预设**（上游 PR #14）。

### Bug 修复与底层优化（含 `kpld/agl`）
- **彻底修复 Windows 下探测智能体弹黑窗闪屏**：在 `kpld/agl`（`00602c3`）中为所有 Windows 子进程入口（`probe_version_sync`、`run_capture_checked`、`base_command`、`kill_tree` 的 `taskkill`、`auth.rs` ACP 登录）补全 `CREATE_NO_WINDOW`。
- **轻量 `models` CLI 探测路径**：为 `antigravity`（`agy models`）、`opencode`（`opencode models`）、`grok`（`grok models`）增加快速探测路径并转发环境变量 `d.env`（失败或为空时自动回退 ACP）。
- **Windows 缺少 `winget` 时自动回退 `npm`**：安装智能体时优先 `winget`，缺失时自动 fallback 到 `npm.cmd install -g`。

### 全 6 平台打包说明
- 包含：`macOS (x86_64 / arm64)`、`Windows (x64 / arm64 setup.exe & zip)`、`Linux (x86_64 / arm64 .deb & tar.gz)`。
- **macOS 未签名提示**：fork 包使用 ad-hoc 签名，首次运行需右键 → 打开，或在终端执行：
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```
