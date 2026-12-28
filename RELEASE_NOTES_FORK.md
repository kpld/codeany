## CodeAny `0.1.55` (Fork Release, built on [`fork-0.1.54`](https://github.com/kpld/codeany/releases/tag/fork-0.1.54))

<details>
<summary><b>English Release Notes</b></summary>

- **WeChat-style screenshot split button (`✂ ▾`)** in the chat composer: click `✂` to capture a screen region directly into attachments, or click `▾` → **Hide window & screenshot** to hide/minimize CodeAny first and restore it automatically after capture (macOS `screencapture -i`, Windows `ms-screenclip:` + clipboard watcher with zero console flash, Linux native tools).
- **Merged upstream pure-Rust native Mermaid diagram rendering** (`mermaid.rs` / `mermaid_view.rs`, zero WebView / zero animations).
- **Lower-power heartbeat (`1 Hz`) & active-window refresh**: Relaxed `reduce_animations` heartbeat from `600ms` to `1000ms`, paused redraws while unfocused/minimized, and refreshed only the active window instead of every window.
- **Legacy Power Saver settings migration**: Automatically infers `reduce_animations = true` when upgrading older configs (`100ms / 480px`) that lacked the field.
- **Windows `VERSIONINFO` metadata**: Embedded `FileVersion`, `ProductVersion`, `ProductName`, `FileDescription`, and `OriginalFilename` into `codeany.exe` via `build.rs` + SDK `rc.exe`.
- **Enhanced `codeany status --json`**: Now also reports `os`, `arch`, and active performance settings (`preset`, `reduce_animations`, `stream_throttle_ms`, `thumbnail_max_px`).
- **Stable macOS self-signing & CI improvements**: Single `macos-15` runner builds both `arm64` native and `x86_64` cross-compiled DMGs signed with a fixed `CodeAny Fork Self-Signed` certificate (prevents TCC permission loss across future upgrades), plus Node.js 24 GitHub Actions upgrades.

> **macOS self-signed note**: Even with the stable self-signed certificate, first launch still needs Gatekeeper approval: right-click → Open, or run `sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app`.

</details>

<details>
<summary><b>中文更新说明</b></summary>

- **新增微信同款 `✂ ▾` 截图按钮**：位于输入框 `+` 旁，点击 `✂` 直接框选截图并插入附件；点击 `▾` 可选「**隐藏窗口截图**」，自动先隐藏/最小化自身，截完（或取消）后自动恢复窗口（macOS `screencapture -i`、Windows `ms-screenclip:` 无黑窗 + 剪贴板监听、Linux 系统截图工具）。
- **合并上游原生 Mermaid 图表渲染功能**（纯 Rust 绘制，零 WebView / 零动画开销）。
- **更省电的心跳策略（1 Hz）与单窗刷新**：`reduce_animations` 心跳由 `600ms` 放宽至 `1000ms`，窗口失焦 / 最小化时暂停刷新，并由整窗 `refresh_windows()` 改为仅刷新当前活跃窗口。
- **老配置省电预设升级迁移**：旧配置缺少 `reduce_animations` 字段且参数为 `100ms / 480px` 时自动推断为 `true`。
- **补全 Windows `codeany.exe` 版本元信息**：通过 `build.rs` 调用 SDK `rc.exe` 写入 `FileVersion`、`ProductVersion`、`ProductName`、`FileDescription`、`OriginalFilename`。
- **增强 `codeany status --json`**：新增 `os`、`arch` 及 `settings`（`preset`、`reduce_animations`、`stream_throttle_ms`、`thumbnail_max_px`）输出，并在人类可读模式补充 `perf:` 行。
- **macOS 固定自签名与 CI 优化**：单台 `macos-15` 串行打包 `arm64` 原生 + `x86_64` 交叉编译，统一使用 `CodeAny Fork Self-Signed` 固定证书签名（后续升级不再掉「屏幕录制 / 辅助功能」TCC 权限），并已升级至 Node.js 24 版 GitHub Actions。

> **macOS 自签名提示**：使用固定自签名证书后，首次启动仍需放行 Gatekeeper：右键 → 打开，或在终端执行：`sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app`。

</details>
