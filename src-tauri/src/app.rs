//! Native shell: windows, menu bar item, notifications and lifecycle.

use crate::automation::{self, Automation};
use crate::i18n;
use perion_lib::device::{self, Action, Handle, Link, Snapshot};
use perion_lib::protocol::features::{Battery, Setting};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
#[cfg(target_os = "macos")]
use tauri::RunEvent;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Rect, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;

const TRAY: &str = "perion";
/// ⌘ on a Mac, Ctrl elsewhere.
#[cfg(target_os = "macos")]
const PRIMARY: Modifiers = Modifiers::SUPER;
#[cfg(not(target_os = "macos"))]
const PRIMARY: Modifiers = Modifiers::CONTROL;
const LOW_BATTERY: u8 = 20;
const HIDDEN_FLAG: &str = "--hidden";

#[derive(Default)]
struct Shell {
    notifications: AtomicBool,
    mini_pinned: AtomicBool,
    /// Lets a tray click on an open popover close it instead of reopening it.
    mini_blurred: Mutex<Option<Instant>>,
    menu_key: Mutex<String>,
    last_link: Mutex<Link>,
    warned_low: AtomicBool,
}

#[derive(Serialize, Deserialize)]
struct Prefs {
    notifications: bool,
    #[serde(default)]
    launch_at_login: bool,
}

#[tauri::command]
fn get_state(device: State<Handle>) -> Snapshot {
    device.snapshot()
}

/// Off the main thread: Bluetooth callbacks are delivered there.
#[tauri::command]
async fn perform(device: State<'_, Handle>, action: Action) -> Result<(), String> {
    let device = device.inner().clone();
    tauri::async_runtime::spawn_blocking(move || device.perform(action))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| i18n::t(&e))
}

#[tauri::command]
fn set_language(app: AppHandle, code: String) {
    i18n::set(&code);
    let _ = app.emit("language", &code);
    app.state::<Shell>().menu_key.lock().unwrap().clear();
    let state = app.state::<Handle>().snapshot();
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || update_tray(&handle, &state));
}

fn prefs_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("prefs.json"))
}

#[tauri::command]
fn get_prefs(app: AppHandle, shell: State<Shell>) -> Prefs {
    Prefs {
        notifications: shell.notifications.load(Ordering::Relaxed),
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
    }
}

#[tauri::command]
fn set_prefs(app: AppHandle, shell: State<Shell>, prefs: Prefs) -> Result<(), String> {
    let login = app.autolaunch();
    if prefs.launch_at_login != login.is_enabled().unwrap_or(false) {
        let result = if prefs.launch_at_login { login.enable() } else { login.disable() };
        result.map_err(|e| format!("{}: {e}", i18n::t("Giriş öğesi değiştirilemedi")))?;
    }
    shell.notifications.store(prefs.notifications, Ordering::Relaxed);
    let path = prefs_path(&app).ok_or(i18n::t("Ayar klasörü bulunamadı."))?;
    std::fs::create_dir_all(path.parent().ok_or(i18n::t("Ayar klasörü bulunamadı."))?).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(&prefs).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_main(app: AppHandle) {
    show_main(&app);
}

#[tauri::command]
fn set_mini_pinned(shell: State<Shell>, pinned: bool) {
    shell.mini_pinned.store(pinned, Ordering::Relaxed);
}

#[tauri::command]
fn open_bluetooth_settings() {
    #[cfg(target_os = "macos")]
    let (program, args) = ("open", ["x-apple.systempreferences:com.apple.BluetoothSettings"]);
    #[cfg(windows)]
    let (program, args) = ("explorer", ["ms-settings:bluetooth"]);
    #[cfg(target_os = "linux")]
    let (program, args) = ("gnome-control-center", ["bluetooth"]);
    let _ = std::process::Command::new(program).args(args).spawn();
}

fn show_main(app: &AppHandle) {
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.hide();
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn toggle_mini(app: &AppHandle, anchor: Rect) {
    let Some(mini) = app.get_webview_window("mini") else { return };
    let shell = app.state::<Shell>();
    let just_closed = shell
        .mini_blurred
        .lock()
        .unwrap()
        .take()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(350));
    if mini.is_visible().unwrap_or(false) || just_closed {
        let _ = mini.hide();
        return;
    }
    let scale = mini.scale_factor().unwrap_or(1.0);
    let at = anchor.position.to_physical::<f64>(scale);
    let size = anchor.size.to_physical::<f64>(scale);
    let width = mini.outer_size().map(|s| s.width as f64).unwrap_or(320.0 * scale);
    // A menu bar is at the top of the screen, a Windows taskbar at the bottom.
    let below = at.y + size.height + 6.0 * scale;
    let y = match (mini.current_monitor(), mini.outer_size()) {
        (Ok(Some(screen)), Ok(window)) if at.y > f64::from(screen.size().height) / 2.0 => {
            at.y - f64::from(window.height) - 6.0 * scale
        }
        _ => below,
    };
    let _ = mini.set_position(PhysicalPosition::new(at.x + size.width / 2.0 - width / 2.0, y));
    let _ = mini.show();
    let _ = mini.set_focus();
}

/// Lowest earbud level, the number that decides how long you can keep listening.
fn earbud_level(battery: &Battery) -> Option<u8> {
    battery.single.or_else(|| [battery.left.level, battery.right.level].into_iter().flatten().min())
}

fn percent(level: Option<u8>) -> String {
    level.map_or("–".into(), |l| format!("{l}%"))
}

fn build_menu(app: &AppHandle, state: &Snapshot) -> tauri::Result<Menu<tauri::Wry>> {
    let status = i18n::t(match state.link {
        Link::Searching => "Kulaklık aranıyor…",
        Link::BluetoothOff => "Bluetooth kapalı",
        Link::NotPaired => "Eşleştirilmiş Huawei kulaklık yok",
        Link::Disconnected => "Bağlı değil",
        Link::Connecting => "Bağlanıyor…",
        Link::Connected => "Bağlı",
        Link::Unreachable => "Kontrol kanalı yanıt vermiyor",
    });
    let mut items: Vec<Box<dyn IsMenuItem<tauri::Wry>>> =
        vec![Box::new(MenuItem::with_id(app, "status", status, false, None::<&str>)?)];
    if let Some(b) = &state.data.battery {
        let pair = format!(
            "{} {}   {} {}   {} {}",
            i18n::t("Sol"),
            percent(b.left.level),
            i18n::t("Sağ"),
            percent(b.right.level),
            i18n::t("Kutu"),
            percent(b.case.level)
        );
        let text = b.single.map_or(pair, |level| percent(Some(level)));
        items.push(Box::new(MenuItem::with_id(app, "battery", text, false, None::<&str>)?));
    }
    if let Some(anc) = &state.data.anc {
        items.push(Box::new(PredefinedMenuItem::separator(app)?));
        for (mode, label) in [(1u8, "Gürültü Engelleme"), (2, "Farkındalık"), (0, "Kapalı")] {
            let item = CheckMenuItem::with_id(app, format!("anc:{mode}"), i18n::t(label), true, anc.mode == mode, None::<&str>)?;
            items.push(Box::new(item));
        }
    }
    items.push(Box::new(PredefinedMenuItem::separator(app)?));
    if matches!(state.link, Link::Disconnected | Link::Unreachable) {
        items.push(Box::new(MenuItem::with_id(app, "connect", i18n::t("Bağlan"), true, None::<&str>)?));
    }
    items.push(Box::new(MenuItem::with_id(app, "open", i18n::t("Perion'ü Aç"), true, None::<&str>)?));
    items.push(Box::new(MenuItem::with_id(app, "quit", i18n::t("Çıkış"), true, Some("CmdOrCtrl+Q"))?));
    let refs: Vec<&dyn IsMenuItem<tauri::Wry>> = items.iter().map(|i| i.as_ref()).collect();
    Menu::with_items(app, &refs)
}

fn update_tray(app: &AppHandle, state: &Snapshot) {
    let Some(tray) = app.tray_by_id(TRAY) else { return };
    let level = state.data.battery.as_ref().and_then(earbud_level);
    let key = format!("{:?}{:?}{:?}", state.link, state.data.battery, state.data.anc);
    let shell = app.state::<Shell>();
    let mut last = shell.menu_key.lock().unwrap();
    if *last == key {
        return;
    }
    *last = key;
    let title = level.map(|l| format!("{l}%")).unwrap_or_default();
    // Windows has no text beside a tray icon; the tooltip carries it there.
    let _ = tray.set_tooltip(Some(format!("Perion {title}")));
    let _ = tray.set_title(Some(title));
    if let Ok(menu) = build_menu(app, state) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    if app.state::<Shell>().notifications.load(Ordering::Relaxed) {
        let _ = app.notification().builder().title(title).body(body).show();
    }
}

fn notify_changes(app: &AppHandle, state: &Snapshot) {
    let shell = app.state::<Shell>();
    let name = state.name.as_deref().unwrap_or("Perion");
    let battery = state.data.battery.as_ref();
    let mut last = shell.last_link.lock().unwrap();
    if state.link != Link::Connected {
        if *last == Link::Connected && state.link == Link::Disconnected {
            notify(app, name, &i18n::t("Bağlantı kesildi"));
            *last = state.link;
        }
        return;
    }
    let Some(battery) = battery else { return };
    if *last != Link::Connected {
        *last = Link::Connected;
        shell.warned_low.store(false, Ordering::Relaxed);
        let pair = format!(
            "{} · {} {} · {} {}",
            i18n::t("Bağlandı"),
            i18n::t("Sol"),
            percent(battery.left.level),
            i18n::t("Sağ"),
            percent(battery.right.level)
        );
        let body = battery
            .single
            .map_or(pair, |level| format!("{} · {}", i18n::t("Bağlandı"), percent(Some(level))));
        notify(app, name, &body);
    }
    match earbud_level(battery) {
        Some(level) if level <= LOW_BATTERY => {
            if !shell.warned_low.swap(true, Ordering::Relaxed) {
                let body = i18n::t("{name} pili %{level}.").replace("{name}", name).replace("{level}", &level.to_string());
                notify(app, &i18n::t("Pil azaldı"), &body);
            }
        }
        Some(level) if level > LOW_BATTERY + 5 => shell.warned_low.store(false, Ordering::Relaxed),
        _ => {}
    }
}

/// ⌥⌘N steps through Cancellation → Awareness → Off from any app.
fn cycle_noise(app: &AppHandle) {
    let Some(anc) = app.state::<Handle>().snapshot().data.anc else { return };
    let (next, label) = match anc.mode {
        1 => (2, "Farkındalık"),
        2 => (0, "Gürültü kontrolü kapalı"),
        _ => (1, "Gürültü engelleme"),
    };
    menu_action(app, &format!("anc:{next}"));
    let name = app.state::<Handle>().snapshot().name;
    notify(app, name.as_deref().unwrap_or("Perion"), &i18n::t(label));
}

fn menu_action(app: &AppHandle, id: &str) {
    let action = match id {
        "open" => return show_main(app),
        "quit" => return app.exit(0),
        "connect" => Action::Connect,
        _ => match id.strip_prefix("anc:").and_then(|m| m.parse().ok()) {
            Some(mode) => Action::Set { setting: Setting::AncMode { mode } },
            None => return,
        },
    };
    // Force a rebuild: macOS toggles the check mark before the earbuds confirm.
    app.state::<Shell>().menu_key.lock().unwrap().clear();
    let app = app.clone();
    std::thread::spawn(move || {
        let device = app.state::<Handle>().inner().clone();
        if let Err(error) = device.perform(action) {
            notify(&app, "Perion", &i18n::t(&error));
        }
        let state = device.snapshot();
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || update_tray(&handle, &state));
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        cycle_noise(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .manage(Shell::default())
        .manage(Automation::default())
        .invoke_handler(tauri::generate_handler![
            get_state,
            perform,
            set_language,
            get_prefs,
            set_prefs,
            open_main,
            set_mini_pinned,
            open_bluetooth_settings,
            automation::get_automation,
            automation::set_automation,
            automation::list_shortcuts,
            automation::test_shortcut,
            automation::open_shortcuts,
            automation::list_apps,
            automation::output_volume
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let notifications = prefs_path(&handle)
                .and_then(|p| std::fs::read_to_string(p).ok())
                .and_then(|s| serde_json::from_str::<Prefs>(&s).ok())
                .map_or(true, |p| p.notifications);
            app.state::<Shell>().notifications.store(notifications, Ordering::Relaxed);

            // The black template icon would vanish on a dark Windows taskbar.
            #[cfg(target_os = "macos")]
            let tray = TrayIconBuilder::with_id(TRAY)
                .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?);
            #[cfg(not(target_os = "macos"))]
            let tray = TrayIconBuilder::with_id(TRAY).icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
            tray
                .show_menu_on_left_click(false)
                .menu(&build_menu(&handle, &Snapshot::default())?)
                .on_menu_event(|app, event| menu_action(app, event.id().as_ref()))
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        rect,
                        ..
                    } = event
                    {
                        toggle_mini(tray.app_handle(), rect);
                    }
                })
                .build(app)?;

            app.manage(device::spawn(move |state| {
                let _ = handle.emit("state", state);
                notify_changes(&handle, state);
                automation::observe(&handle, state);
                let (app, state) = (handle.clone(), state.clone());
                let _ = handle.run_on_main_thread(move || update_tray(&app, &state));
            }));

            automation::start(app.handle());

            // Another app may own the combination; the menu still works then.
            let shortcut = Shortcut::new(Some(PRIMARY | Modifiers::ALT), Code::KeyN);
            if let Err(error) = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(app).register(shortcut) {
                eprintln!("global shortcut unavailable: {error}");
            }

            if !std::env::args().any(|a| a == HIDDEN_FLAG) {
                show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing keeps monitoring in the menu bar; Quit ends the app.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Focused(false) if window.label() == "mini" => {
                let shell = window.state::<Shell>();
                if !shell.mini_pinned.load(Ordering::Relaxed) && window.is_visible().unwrap_or(false) {
                    *shell.mini_blurred.lock().unwrap() = Some(Instant::now());
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("failed to start Perion")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = _event {
                show_main(_app);
            }
        });
}
