## CodeAny `0.1.55` (Fork Release, built on [`fork-0.1.54`](https://github.com/kpld/codeany/releases/tag/fork-0.1.54))

<details>
<summary><b>English Release Notes</b></summary>

- **WeChat-style screenshot split button (`✂ ▾`)** in the chat composer: click `✂` to capture a screen region directly into attachments, or click `▾` → **Hide window & screenshot** to hide/minimize CodeAny first and restore it automatically after capture (uses macOS `screencapture -i`, Windows `ms-screenclip:` + clipboard watcher with zero console flash, and Linux native tools).
- **Merged upstream pure-Rust native Mermaid diagram rendering** (`mermaid.rs` / `mermaid_view.rs`, zero WebView / zero animations).
- **CI improvement**: Switched `macos-x86_64` to cross-compile on Apple Silicon `macos-15` alongside native `macos-arm64`.

> **macOS unsigned note**: On first launch, right-click → Open, or run: `sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app`

</details>

<details>
<summary><b>中文更新说明</b></summary>

- **新增微信同款 `✂ ▾` 截图按钮**：位于输入框 `+` 旁，点击 `✂` 直接框选截图并插入附件；点击 `▾` 可选「**隐藏窗口截图**」，自动先隐藏/最小化自身，截完（或取消）后自动恢复窗口（macOS 走 `screencapture -i`、Windows 走 `ms-screenclip:` 无黑窗 + 剪贴板监听、Linux 自动调用系统截图工具）。
- **合并上游原生 Mermaid 图表渲染功能**（纯 Rust 绘制，零 WebView / 零动画开销）。
- **CI 优化**：`macos-x86_64` 改为在 `macos-15`（Apple Silicon）上交叉编译，与 `macos-arm64` 原生并跑，大幅减少 Intel 队列排队超时。

> **macOS 未签名提示**：首次运行右键 → 打开，或在终端执行：`sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app`

</details>
