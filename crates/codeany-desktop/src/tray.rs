//! Cross-platform system tray icon (Windows, macOS, Linux).
//!
//! Uses `tray-icon` with the GTK-free `ksni` (StatusNotifierItem D-Bus) backend
//! on Linux, native `NSStatusItem` on macOS, and Win32 `Shell_NotifyIconW` on
//! Windows.

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui_kit::{App, Global};
use image::imageops::FilterType;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
#[cfg(target_os = "linux")]
use tray_icon::MouseButtonState;
use tray_icon::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::i18n::t;

const SHOW_ID: &str = "tray.show";
const QUIT_ID: &str = "tray.quit_completely";
const ICON_PNG: &[u8] = include_bytes!("../../../assets/codeany.png");

enum TrayAction {
    Show,
    QuitCompletely,
}

struct TrayState {
    tray: Option<TrayIcon>,
    show_item: MenuItem,
    quit_item: MenuItem,
}

impl Global for TrayState {}

fn load_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_PNG).ok()?;
    let target = if cfg!(target_os = "macos") { 44 } else { 32 };
    let resized = if img.width() == target && img.height() == target {
        img.to_rgba8()
    } else {
        img.resize_exact(target, target, FilterType::Lanczos3).to_rgba8()
    };
    let (width, height) = resized.dimensions();
    Icon::from_rgba(resized.into_raw(), width, height).ok()
}

/// Whether the system tray icon is currently active.
pub fn is_available(cx: &App) -> bool {
    cx.try_global::<TrayState>()
        .is_some_and(|state| state.tray.is_some())
}

/// Initialize the system tray icon and its menu/click event bridge.
///
/// Must be called on the main thread after `gpui_kit::init(cx)`.
pub fn init(cx: &mut App) {
    let Some(icon) = load_icon() else {
        eprintln!("codeany: could not decode tray icon PNG");
        return;
    };

    let show_item = MenuItem::with_id(SHOW_ID, t("Show CodeAny"), true, None);
    let quit_item = MenuItem::with_id(QUIT_ID, t("Quit CodeAny Completely"), true, None);
    let menu = Menu::new();
    if let Err(err) = menu.append(&show_item) {
        eprintln!("codeany: could not build tray menu: {err:#}");
        return;
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    if let Err(err) = menu.append(&quit_item) {
        eprintln!("codeany: could not build tray menu: {err:#}");
        return;
    }

    let tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("CodeAny")
        .with_icon(icon)
        // Windows: right-click shows menu, left double-click brings window to front.
        // macOS: standard menu bar behavior opens the menu on left-click.
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .build()
    {
        Ok(tray) => tray,
        Err(err) => {
            eprintln!("codeany: could not create system tray icon: {err:#}");
            return;
        }
    };

    let (tx, mut rx) = mpsc::unbounded::<TrayAction>();

    let menu_tx = tx.clone();
    let show_id = MenuId::new(SHOW_ID);
    let quit_id = MenuId::new(QUIT_ID);
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
        if event.id == show_id {
            let _ = menu_tx.unbounded_send(TrayAction::Show);
        } else if event.id == quit_id {
            let _ = menu_tx.unbounded_send(TrayAction::QuitCompletely);
        }
    })));

    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| match event {
        TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => {
            let _ = tx.unbounded_send(TrayAction::Show);
        }
        #[cfg(target_os = "linux")]
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => {
            let _ = tx.unbounded_send(TrayAction::Show);
        }
        _ => {}
    }));

    cx.set_global(TrayState {
        tray: Some(tray),
        show_item,
        quit_item,
    });

    cx.spawn(async move |cx| {
        while let Some(action) = rx.next().await {
            let _ = cx.update(|cx| match action {
                TrayAction::Show => crate::background::show(cx),
                TrayAction::QuitCompletely => crate::background::quit_completely(cx),
            });
        }
    })
    .detach();
}

/// Update tray menu labels after the application language changes.
pub fn refresh_menu(cx: &App) {
    if let Some(state) = cx.try_global::<TrayState>() {
        state.show_item.set_text(t("Show CodeAny"));
        state.quit_item.set_text(t("Quit CodeAny Completely"));
    }
}

/// Remove the system tray icon immediately before quitting.
pub fn shutdown(cx: &mut App) {
    if cx.has_global::<TrayState>() {
        cx.global_mut::<TrayState>().tray.take();
    }
}
