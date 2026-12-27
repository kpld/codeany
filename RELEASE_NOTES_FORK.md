## CodeAny `0.1.54` (Fork Release, built on [`fork-0.1.53`](https://github.com/kpld/codeany/releases/tag/fork-0.1.53))

<details>
<summary><b>English Release Notes</b></summary>

### Changes since `fork-0.1.53`
- **Low-frequency (~1.67 Hz) on-demand heartbeat indicator in Reduce animations mode** (PR #1): Adds a single app-wide `600ms` heartbeat timer that performs **zero window refreshes while idle** (`AtomicBool::swap` only). When `reduce_animations` is enabled and a task is actively running, it gently drives:
  - `90°`-step rotating `LoaderCircle` (`style::spinner` and `chat-tab-spin`)
  - Animated trailing dots (`""`, `"."`, `".."`, `"..."`) on the live status and bot typing lines
  - `1.0 ↔ 0.45` opacity pulsing on working thread and terminal status dots
  - Update badges and `bots::working_avatar` remain completely static.
- **Upgraded Rust toolchain to `1.101.0` & enabled `trim-paths = "object"`**: Strips local absolute build paths and usernames from release binaries for better privacy and reproducibility.
- **CI release job fix**: Added `actions/checkout@v4` to the `release` job so bilingual release notes attach automatically.

### Packages (All 6 Platforms)
- Includes: `macOS (x86_64 / arm64)`, `Windows (x64 / arm64 setup.exe & zip)`, `Linux (x86_64 / arm64 .deb & tar.gz)`.
- **macOS unsigned note**: Fork builds are ad-hoc signed. On first launch, right-click → Open, or run:
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

For the ~96% CPU reduction benchmark and earlier patches, see [`fork-0.1.53`](https://github.com/kpld/codeany/releases/tag/fork-0.1.53) and [`fork-0.1.52`](https://github.com/kpld/codeany/releases/tag/fork-0.1.52).

</details>

<details>
<summary><b>中文更新说明</b></summary>

### 相比 `fork-0.1.53` 的新增与修复
- **低频单定时器心跳指示（减少动画模式下保留运行动态感）**（PR #1）：新增全 App 唯一的 `600ms`（约 `1.67 Hz`）按需心跳定时器，**闲置时零重绘**（仅检查 `AtomicBool`，不调用 `cx.refresh_windows()`）。开启「减少动画效果」且有任务正在运行时，轻柔驱动：
  - `style::spinner` 与顶部标签页 `LoaderCircle` 按 `90°` 步进旋转
  - 对话底部实时状态行与 Bot 输入行末尾循环显示 `"" / "." / ".." / "..."`
  - 左侧线程与终端运行中圆点透明度在 `1.0 ↔ 0.45` 间切换
  - 更新提示徽章与 `bots::working_avatar` 头像保持完全静止。
- **升级工具链至 Rust `1.101.0` 并开启 `trim-paths = "object"`**：自动擦除 release 二进制中的本机绝对路径和用户名，提升隐私与构建可复现性。
- **修复自动发版说明缺失问题**：`build-fork.yml` 的 `release` job 补齐 `actions/checkout@v4`，以后自动发布的 Release 均会附带完整双语说明。

### 全 6 平台打包说明
- 包含：`macOS (x86_64 / arm64)`、`Windows (x64 / arm64 setup.exe & zip)`、`Linux (x86_64 / arm64 .deb & tar.gz)`。
- **macOS 未签名提示**：fork 包使用 ad-hoc 签名，首次运行需右键 → 打开，或在终端执行：
  ```bash
  sudo xattr -dr com.apple.quarantine /Applications/CodeAny.app
  ```

此前包含的 CPU 直降 ~96% 实测对比与其他补丁见 [`fork-0.1.53`](https://github.com/kpld/codeany/releases/tag/fork-0.1.53) 与 [`fork-0.1.52`](https://github.com/kpld/codeany/releases/tag/fork-0.1.52)。

</details>
