//! Interactive region screenshot capture wired into the chat composer.
//!
//! Uses each OS's built-in screen capture tool (zero extra dependencies):
//! - macOS: `screencapture -i -x <file>`
//! - Windows: `ms-screenclip:` + clipboard image watcher (`save_pasted_image`)
//! - Linux: `gnome-screenshot -a`, `xfce4-screenshooter -r`, `scrot -s`, or `import`

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::*;

use crate::agent_panel::AgentPanel;

fn new_screenshot_path() -> PathBuf {
    let dir = std::env::temp_dir().join("codeany-screenshots");
    let _ = std::fs::create_dir_all(&dir);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    dir.join(format!("screenshot-{ts}.png"))
}

/// Start an interactive region screenshot and attach the result to `panel`.
/// When `hide_window` is `true`, hides/minimizes CodeAny briefly before capture
/// and restores it afterwards (WeChat-style "隐藏窗口截图").
pub fn capture_and_attach(
    panel: WeakEntity<AgentPanel>,
    hide_window: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let prev_clip_bytes: Option<Vec<u8>> = if cfg!(windows) {
        cx.read_from_clipboard().and_then(|item| {
            item.entries().iter().find_map(|entry| match entry {
                ClipboardEntry::Image(img) => Some(img.bytes.clone()),
                _ => None,
            })
        })
    } else {
        None
    };

    if hide_window {
        #[cfg(target_os = "macos")]
        cx.hide();
        #[cfg(not(target_os = "macos"))]
        window.minimize_window();
    }

    let wait_before = if hide_window {
        Duration::from_millis(280)
    } else {
        Duration::from_millis(0)
    };

    window
        .spawn(cx, async move |cx| {
        if !wait_before.is_zero() {
            cx.background_executor().timer(wait_before).await;
        }

        #[cfg(windows)]
        let captured = capture_windows(prev_clip_bytes, cx).await;

        #[cfg(not(windows))]
        let captured = {
            let _ = prev_clip_bytes;
            cx.background_executor()
                .spawn(async move { capture_unix() })
                .await
        };

        let _ = cx.update(|window, cx| {
            if hide_window {
                window.activate_window();
                cx.activate(true);
            }
            if let Some(path) = captured {
                panel
                    .update(cx, |this, cx| {
                        this.attach_screenshot(path, cx);
                        this.focus_composer(window, cx);
                    })
                    .ok();
            }
        });
    })
    .detach();
}

#[cfg(target_os = "macos")]
fn capture_unix() -> Option<PathBuf> {
    let path = new_screenshot_path();
    let status = std::process::Command::new("screencapture")
        .args(["-i", "-x"])
        .arg(&path)
        .status()
        .ok()?;
    if status.success()
        && path.exists()
        && std::fs::metadata(&path).map(|m| m.len() > 0).unwrap_or(false)
    {
        Some(path)
    } else {
        let _ = std::fs::remove_file(&path);
        None
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn capture_unix() -> Option<PathBuf> {
    let path = new_screenshot_path();
    let candidates: &[(&str, &[&str])] = &[
        ("gnome-screenshot", &["-a", "-f"]),
        ("xfce4-screenshooter", &["-r", "-s"]),
        ("scrot", &["-s"]),
        ("import", &[]),
    ];
    for (bin, args) in candidates {
        let ok = std::process::Command::new(bin)
            .args(*args)
            .arg(&path)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok && path.exists() && std::fs::metadata(&path).map(|m| m.len() > 0).unwrap_or(false) {
            return Some(path);
        }
    }
    let _ = std::fs::remove_file(&path);
    None
}

#[cfg(windows)]
async fn capture_windows(prev_clip_bytes: Option<Vec<u8>>, cx: &mut AsyncWindowContext) -> Option<PathBuf> {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Launch Windows Snipping Tool overlay cleanly without flashing a console.
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-screenclip:")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();

    // Poll clipboard for up to 60s for a new image (240 * 250ms).
    for _ in 0..240 {
        cx.background_executor()
            .timer(Duration::from_millis(250))
            .await;
        let saved: Option<PathBuf> = cx
            .update(|_, cx| {
                let item = cx.read_from_clipboard()?;
                for entry in item.entries() {
                    if let ClipboardEntry::Image(img) = entry {
                        if prev_clip_bytes.as_deref() != Some(img.bytes.as_slice()) {
                            return crate::threads::save_pasted_image(img);
                        }
                    }
                }
                None
            })
            .ok()
            .flatten();
        if saved.is_some() {
            return saved;
        }
    }
    None
}
