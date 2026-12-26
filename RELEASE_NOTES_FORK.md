## CodeAny `0.1.53` (Fork Release, built on [`fork-0.1.52`](https://github.com/kpld/codeany/releases/tag/fork-0.1.52))

<details>
<summary><b>English Release Notes</b></summary>

### Changes since `fork-0.1.52`
- **Reduce animations option to slash idle/streaming CPU** (`reduce-animations`): Added a **Reduce animations** toggle under *Settings → Performance & memory* (enabled automatically in **Power saver** preset). Replaces all infinite `.repeat()` animations (`chat-tab-spin`, `thread-status-pulse`, `install-update-pulse`, `install-update-nudge`, `bots::working_avatar`, terminal status pulse dots), both `ShimmerText` instances, and all 12 `Spinner::new()` instances with static indicators to stop GPUI from repainting the entire window every frame (significantly lowering CPU & macOS WindowServer usage).
- **macOS `⌘H` Hide CodeAny shortcut** (`macos-cmd-h-hide`): Added the standard `Hide CodeAny` menu item and `cmd-h` keybinding on macOS calling `cx.hide()`.
- **Hide console window when spawning headless browser host on Windows** (`browser-host-no-window`, upstream PR #10): Added `CREATE_NO_WINDOW` in `browser_host::ensure_chromium`.
- **Self-hosted fork dependencies & maintenance**: Switched `agl`, `agc-core`, `nex`/`nex-proto`, and `imc` CI builds to `kpld/*` forks; fixed `codeany-core` test structs for `agl v0.3.31` (`auth_actions` / `error_code`); pointed About/Feedback links to `kpld/codeany`; raised macOS CI timeout to `60m`.

### Packages (All 6 Platforms)
- Includes: `macOS (x86_64 / arm64)`, `Windows (x64 / arm64 setup.exe & zip)`, `Linux (x86_64 / arm64 .deb & tar.gz)`.
- **macOS unsigned note**: Fork builds are ad-hoc signed. On first launch, right-click → Open, or run:
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

For all earlier patches, see [`fork-0.1.52`](https://github.com/kpld/codeany/releases/tag/fork-0.1.52).

</details>

<details>
<summary><b>中文更新说明</b></summary>

### 相比 `fork-0.1.52` 的新增与修复
- **新增「减少动画效果」开关，大幅降低 CPU 占用**（`reduce-animations`）：在「设置 → 性能与内存」中新增开关，**省电模式默认开启**。开启后将全部无限 `.repeat()` 动画（`chat-tab-spin`、`thread-status-pulse`、`install-update-pulse`、`install-update-nudge`、`bots::working_avatar`、终端状态脉冲圆点）、2 处 `ShimmerText` 和全部 12 处 `Spinner::new()` 替换为静态图标/圆点/文本，防止 GPUI 每帧整窗重绘（显著降低对话和常驻时的 CPU 与 macOS `WindowServer` 占用）。
- **补齐 macOS `⌘H` 隐藏到后台快捷键**（`macos-cmd-h-hide`）：在 `CodeAny` 应用菜单新增「隐藏 CodeAny」并绑定 `cmd-h` 调用 `cx.hide()`。
- **修复 Windows 启动 headless 浏览器弹黑窗**（`browser-host-no-window`，上游 PR #10）：为 `browser_host::ensure_chromium` 补上 `CREATE_NO_WINDOW`。
- **仓库独立维护与工程改进**：`agl`、`agc-core`、`nex`/`nex-proto`、`imc` 全部切换至 `kpld/*` fork；修复 `codeany-core` 测试代码兼容 `agl v0.3.31`（补齐 `auth_actions` / `error_code`）；「关于 / 反馈」链接指向 `kpld/codeany`；macOS CI 超时放宽至 `60` 分钟。

### 全 6 平台打包说明
- 包含：`macOS (x86_64 / arm64)`、`Windows (x64 / arm64 setup.exe & zip)`、`Linux (x86_64 / arm64 .deb & tar.gz)`。
- **macOS 未签名提示**：fork 包使用 ad-hoc 签名，首次运行需右键 → 打开，或在终端执行：
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

此前包含的补丁说明见 [`fork-0.1.52`](https://github.com/kpld/codeany/releases/tag/fork-0.1.52)。

</details>
