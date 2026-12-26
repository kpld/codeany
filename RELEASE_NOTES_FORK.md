## CodeAny `0.1.53` (Fork Release, based on upstream `v0.1.51`)

<details>
<summary><b>English Release Notes</b></summary>

### New in `0.1.53`
- **Reduce animations option to slash idle/streaming CPU** (`reduce-animations`): Added a **Reduce animations** toggle under *Settings → Performance & memory* (enabled automatically in **Power saver** preset). Replaces all infinite `.repeat()` animations (`chat-tab-spin`, `thread-status-pulse`, `install-update-pulse`, `install-update-nudge`) and all 7 `Spinner::new()` instances with static indicators to stop GPUI from repainting the entire window every frame (significantly lowering CPU & macOS WindowServer usage).
- **Hide console window when spawning headless browser host on Windows** (`browser-host-no-window`, upstream PR #10): Added `CREATE_NO_WINDOW` in `browser_host::ensure_chromium`.
- **macOS `⌘H` Hide CodeAny shortcut** (`macos-cmd-h-hide`): Added the standard `Hide CodeAny` menu item and `cmd-h` keybinding on macOS calling `cx.hide()`.
- **Self-hosted fork dependencies**: Switched `agl`, `agc-core`, `nex`/`nex-proto`, and `imc` CI builds to `kpld/*` forks; fixed `codeany-core` test structs for `agl v0.3.31` (`auth_actions` / `error_code`); raised macOS CI timeout to `60m`.

### Earlier Fork Features & Fixes (included from `0.1.52`)
- **Performance & memory presets (3 modes + custom)** (`perf-and-memory-settings`): Added **Power saver / Balanced / High performance** presets and custom tuning for agent idle timeout, max concurrent live agent processes, streaming render throttle interval, max cached chat thumbnail dimension (saves iGPU/GPU memory), and Markdown caching.
- **Configurable chat content & composer width presets** (`configurable-chat-widths`, upstream PR #14): Adjust conversation content area and composer widths from Settings for comfortable reading and typing on wide screens.
- **Show agent names under model picker left rail icons** (`model-picker-agent-labels`): Widened the left rail from `56px` to `88px` (outer picker `700px → 732px`), rendering a centered truncated label under each agent icon with a full-name tooltip on hover to easily tell cloned agents apart (e.g. `Claude-GLM`, `OpenCode-GLM`).
- **Cross-platform system tray icon** (`system-tray`): Added `tray-icon 0.28` (`ksni` backend on Linux with no GTK dependency) and `QuitMode::Explicit`; Windows supports right-click menu ("Show CodeAny" / "Quit CodeAny"), left double-click to restore, and staying in tray when closing the main window with background mode enabled.
- **Pure-UI zero-manual-config custom model providers**: Supported UI-only custom provider configuration (with Zhipu GLM / Xiaomi MiMo / DeepSeek presets) and automatic directory isolation or env-var injection across **Codex, Claude Code, OpenCode, Pi, OMP, Hermes, and OpenClaw** (`CLAUDE_CONFIG_DIR`, `OPENCODE_CONFIG`, `PI_CODING_AGENT_DIR`, `OPENCLAW_HOME`, etc.).
- **Syntax highlighting** (`tree-sitter-languages`): Enabled `tree-sitter-languages` feature on `gpui-kit`.
- **UI polish** (`ui-polish`): Unified dialog close button (`dialog_close_dot`), refined Usage panel header spacing, close dot placement, and tooltip.

### Bug Fixes & Under-the-Hood Optimizations (incl. `kpld/agl`)
- **Eliminated Windows console flash when probing agents** (`agl-no-flash-and-models-cli` / `kpld/agl` `00602c3`): Applied `CREATE_NO_WINDOW` to all Windows subprocess entrypoints (`probe_version_sync`, `run_capture_checked`, `base_command`, `kill_tree` `taskkill`, and `auth.rs` ACP login).
- **Lightweight `models` CLI probe paths**: Added fast `models` subcommand probes for `antigravity` (`agy models`), `opencode` (`opencode models`), and `grok` (`grok models`) with `d.env` forwarding (automatically falling back to ACP if empty or failing).
- **Fixed offline / delayed send failure state** (`fix-offline-send-failed`): Aligned `hub_view`'s `optimistic_pending` queue with backend `pending_prompts`.
- **Windows `winget` → `npm` install fallback** (`windows-winget-npm-fallback`): Automatically falls back to `npm.cmd install -g` when `winget` is missing on Windows.

### Packages (All 6 Platforms)
- Includes: `macOS (x86_64 / arm64)`, `Windows (x64 / arm64 setup.exe & zip)`, `Linux (x86_64 / arm64 .deb & tar.gz)`.
- **macOS unsigned note**: Fork builds are ad-hoc signed. On first launch, right-click → Open, or run:
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

</details>

<details>
<summary><b>中文更新说明</b></summary>

### `0.1.53` 新增与修复
- **新增「减少动画效果」开关，大幅降低 CPU 占用**（`reduce-animations`）：在「设置 → 性能与内存」中新增开关，**省电模式默认开启**。开启后将全部无限 `.repeat()` 动画（`chat-tab-spin`、`thread-status-pulse`、`install-update-pulse`、`install-update-nudge`）和 7 处 `Spinner::new()` 替换为静态图标/圆点，防止 GPUI 每帧整窗重绘（显著降低对话和常驻时的 CPU 与 macOS `WindowServer` 占用）。
- **修复 Windows 启动 headless 浏览器弹黑窗**（`browser-host-no-window`，上游 PR #10）：为 `browser_host::ensure_chromium` 补上 `CREATE_NO_WINDOW`。
- **补齐 macOS `⌘H` 隐藏到后台快捷键**（`macos-cmd-h-hide`）：在 `CodeAny` 应用菜单新增「隐藏 CodeAny」并绑定 `cmd-h` 调用 `cx.hide()`。
- **依赖全部切换至 `kpld/*` fork**（`agl`、`agc-core`、`nex`、`imc`），同步修复 `codeany-core` 测试代码兼容 `agl v0.3.31`（补齐 `auth_actions` / `error_code`），并将 macOS CI 超时放宽至 `60` 分钟。

### 此前 `0.1.52` 已包含的补丁
- **性能与内存设置（三种预设 + 自定义）**（`perf-and-memory-settings`）：新增「**省电 / 均衡模式 / 高效模式**」三种预设及自定义项，可调节智能体空闲超时、最大并发活跃进程数、流式渲染刷新间隔、聊天图片缩略图最大边长（节省核显/GPU 显存）及 Markdown 缓存策略。
- **可配置对话内容区与输入框宽度预设**（`configurable-chat-widths`，上游 PR #14）：支持在设置中调整会话内容区与底部输入框宽度，宽屏阅读与输入更舒适。
- **模型选择器左侧显示智能体名称**（`model-picker-agent-labels`）：左侧边栏宽度从 `56px` 扩至 `88px`（外框同步 `700px → 732px`），每个智能体在图标下方居中单行截断显示名称，悬停显示完整名称 Tooltip，方便区分复刻智能体（如 `Claude-GLM`、`OpenCode-GLM` 等）。
- **跨平台系统托盘图标**（`system-tray`）：引入 `tray-icon 0.28`（Linux 使用 `ksni`，无 GTK 依赖）及 `QuitMode::Explicit`；Windows 右键弹菜单（「显示 CodeAny」/「完全退出 CodeAny」），左键双击回到前台，关闭主窗口且开启后台运行时保持托盘常驻。
- **纯 UI 零手动配置自定义模型提供商**：为 **Codex / Claude Code / OpenCode / Pi / OMP / Hermes / OpenClaw** 全部支持纯 UI 配置自定义提供商（内置智谱 GLM / 小米 MiMo / DeepSeek 预设）并自动隔离配置目录或注入环境变量（`CLAUDE_CONFIG_DIR`、`OPENCODE_CONFIG`、`PI_CODING_AGENT_DIR`、`OPENCLAW_HOME` 等）。
- **代码语法高亮**（`tree-sitter-languages`）：启用 `gpui-kit` 的 `tree-sitter-languages` 特性。
- **UI 细节打磨**（`ui-polish`）：统一对话框关闭圆点组件 `dialog_close_dot`，优化 Usage 面板顶部留白与关闭按钮交互/Tooltip。

### Bug 修复与底层优化（含 `kpld/agl`）
- **彻底修复 Windows 下探测智能体弹黑窗闪屏**（`agl-no-flash-and-models-cli` / `kpld/agl` `00602c3`）：为所有 Windows 子进程入口（`probe_version_sync`、`run_capture_checked`、`base_command`、`kill_tree` 的 `taskkill`、`auth.rs` ACP 登录）补全 `CREATE_NO_WINDOW`。
- **轻量 `models` CLI 探测路径**：为 `antigravity`（`agy models`）、`opencode`（`opencode models`）、`grok`（`grok models`）增加快速探测路径并转发环境变量 `d.env`（失败或为空时自动回退 ACP）。
- **修复离线 / 延迟场景下发送消息状态异常**（`fix-offline-send-failed`）：优化 `hub_view` 的乐观发送队列（`optimistic_pending`）与后端 `pending_prompts` 的状态对齐。
- **Windows 缺少 `winget` 时自动回退 `npm`**（`windows-winget-npm-fallback`）：安装智能体时优先 `winget`，缺失时自动 fallback 到 `npm.cmd install -g`。

### 全 6 平台打包说明
- 包含：`macOS (x86_64 / arm64)`、`Windows (x64 / arm64 setup.exe & zip)`、`Linux (x86_64 / arm64 .deb & tar.gz)`。
- **macOS 未签名提示**：fork 包使用 ad-hoc 签名，首次运行需右键 → 打开，或在终端执行：
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

</details>
