mod clipboard;
mod commands;
mod monitor;
mod notes;
mod settings;
mod window;

use std::sync::atomic::Ordering::Relaxed;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
type Result<T> = std::result::Result<T, String>;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

struct Shared {
    settings: settings::Settings,
    notes: notes::Notes,
    panel: window::Panel,
    clips: clipboard::Clips,
    monitor: monitor::Monitor,
}
impl Shared {
    fn config(&self) -> settings::Config {
        self.settings.config.lock().unwrap().clone()
    }
}
#[tauri::command]
fn get_state(window: tauri::WebviewWindow, state: tauri::State<'_, Shared>) -> serde_json::Value {
    let config = state.config();
    if window.label() != "main" {
        return serde_json::json!({"config":config});
    }
    let hist = state.clips.history.lock().unwrap();
    serde_json::json!({"config":config,"note":*state.notes.text.lock().unwrap(),"clips":hist.clips,
 "paused":hist.paused,"pinned":state.panel.fixed(),"visible":state.panel.shown()})
}
#[tauri::command]
fn quit_ready(app: AppHandle) {
    app.exit(0)
}
fn tray(a: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(a, "show", "展开 / 收起", true, None::<&str>)?;
    let settings = MenuItem::with_id(a, "settings", "设置", true, None::<&str>)?;
    let exit = MenuItem::with_id(a, "exit", "退出 Layer", true, None::<&str>)?;
    let menu = Menu::with_items(a, &[&toggle, &settings, &exit])?;
    TrayIconBuilder::new()
        .tooltip("Layer")
        .icon(a.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|a, e| match e.id.as_ref() {
            "show" => window::toggle(a),
            "settings" => {
                let a = a.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = settings::open_settings(a).await;
                });
            }
            "exit" => {
                if a.state::<Shared>().panel.ready.load(Relaxed) {
                    let _ = a.emit_to("main", "quit-request", ());
                } else {
                    a.exit(0)
                }
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                window::toggle(tray.app_handle())
            }
        })
        .build(a)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|a, _, _| {
            if a.try_state::<Shared>().is_some() {
                window::show(a, true)
            }
        }))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_state,
            quit_ready,
            settings::save_config,
            settings::open_settings,
            notes::save_note,
            clipboard::copy_clip,
            commands::execute,
            window::height::resize_panel,
            window::finish_hide,
            window::set_busy,
            window::ready
        ])
        .setup(|app| {
            let a = app.handle();
            let main = a.get_webview_window("main").unwrap();
            let dir = a.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let notes = notes::Notes::load(dir.join("note.txt"))?;
            let settings = settings::Settings::load(a, dir);
            let (clips, clip_rx) = clipboard::Clips::new();
            let (monitor, monitor_rx) = monitor::Monitor::new();
            let mut panel = window::Panel::default();
            panel.hwnd = main.hwnd()?.0 as isize;
            a.manage(Shared {
                settings,
                notes,
                panel,
                clips,
                monitor,
            });
            window::install(a).map_err(std::io::Error::other)?;
            clipboard::start(a.clone(), clip_rx);
            monitor::start(a.clone(), monitor_rx);
            tray(a)?;
            let key = a.state::<Shared>().config().hotkey;
            if settings::register(a, &key).is_err() {
                let s = a.state::<Shared>();
                s.settings.config.lock().unwrap().hotkey = String::new();
                unsafe {
                    use windows_sys::Win32::UI::WindowsAndMessaging::*;
                    MessageBoxW(
                        std::ptr::null_mut(),
                        wide("全局快捷键不可用，请从托盘打开设置，重新选择快捷键。").as_ptr(),
                        wide("Layer").as_ptr(),
                        MB_OK | MB_ICONWARNING,
                    );
                }
            }
            Ok(())
        })
        .on_window_event(|w, event| {
            if w.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    window::hide(w.app_handle());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("无法启动 Layer");
}
