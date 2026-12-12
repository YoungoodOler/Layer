use crate::{window, Result, Shared};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub theme: String,
    pub opacity: u32,
    pub width: i32,
    pub side: String,
    pub edge: bool,
    pub open_delay: u64,
    pub close_delay: u64,
    pub hotkey: String,
    pub autostart: bool,
    pub order: Vec<String>,
    pub disabled: Vec<String>,
    pub collapsed: Vec<String>,
    pub interval: u64,
    pub images: bool,
    pub sensitive: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            opacity: 91,
            width: 340,
            side: "right".into(),
            edge: true,
            open_delay: 160,
            close_delay: 450,
            hotkey: "Ctrl+Alt+Space".into(),
            autostart: false,
            order: ["notes", "clipboard", "system"].map(String::from).to_vec(),
            disabled: vec![],
            collapsed: vec![],
            interval: 1,
            images: true,
            sensitive: true,
        }
    }
}
impl Config {
    pub fn enabled(&self, id: &str) -> bool {
        !self.disabled.iter().any(|x| x == id)
    }
    pub fn sample(&self) -> bool {
        self.enabled("system") && !self.collapsed.iter().any(|x| x == "system")
    }
    fn valid(&self) -> bool {
        let mut order = self.order.clone();
        order.sort();
        matches!(self.theme.as_str(), "dark" | "light" | "system")
            && matches!(self.side.as_str(), "left" | "right")
            && (60..=100).contains(&self.opacity)
            && (280..=600).contains(&self.width)
            && self.open_delay <= 2000
            && self.close_delay <= 5000
            && (1..=10).contains(&self.interval)
            && order == ["clipboard", "notes", "system"]
            && self
                .disabled
                .iter()
                .chain(&self.collapsed)
                .all(|id| order.contains(id))
    }
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes)
        .and_then(|_| fs::rename(&temp, path))
        .map_err(|_| "无法保存本地数据，请检查磁盘及权限".into())
}
pub struct Settings {
    pub dir: PathBuf,
    pub config: Mutex<Config>,
    changing: Mutex<()>,
}
impl Settings {
    pub fn load(app: &AppHandle, dir: PathBuf) -> Self {
        let mut c: Config = fs::read(dir.join("config.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Config>(&b).ok())
            .filter(Config::valid)
            .unwrap_or_default();
        c.autostart = app.autolaunch().is_enabled().unwrap_or(false);
        Self {
            dir,
            config: Mutex::new(c),
            changing: Mutex::new(()),
        }
    }
}
pub fn register(app: &AppHandle, key: &str) -> Result<Shortcut> {
    let shortcut = key.parse::<Shortcut>().map_err(|_| "无效的快捷键")?;
    if shortcut.mods.is_empty() {
        return Err("快捷键需要组合键".into());
    }
    app.global_shortcut()
        .on_shortcut(shortcut, |a, _, e| {
            if e.state == ShortcutState::Pressed {
                window::toggle(a)
            }
        })
        .map_err(|_| "快捷键已被占用或不可用")?;
    Ok(shortcut)
}
fn autorun(app: &AppHandle, on: bool) -> Result<()> {
    let mgr = app.autolaunch();
    (if on { mgr.enable() } else { mgr.disable() }).map_err(|_| "无法更新开机自启动".into())
}
#[tauri::command]
pub async fn save_config(app: AppHandle, config: Config) -> Result<()> {
    if !config.valid() {
        return Err("设置值无效".into());
    }
    let s = app.state::<Shared>();
    let st = &s.settings;
    let _guard = st.changing.lock().unwrap();
    let old = s.config();
    let previous = old.hotkey.parse::<Shortcut>().ok();
    let changed = previous != config.hotkey.parse::<Shortcut>().ok();
    let new = if changed {
        Some(register(&app, &config.hotkey)?)
    } else {
        None
    };
    let result = (|| {
        if old.autostart != config.autostart {
            autorun(&app, config.autostart)?;
        }
        atomic_write(
            &st.dir.join("config.json"),
            &serde_json::to_vec_pretty(&config).unwrap(),
        )
    })();
    if let Err(e) = result {
        if let Some(key) = new {
            let _ = app.global_shortcut().unregister(key);
        }
        if old.autostart != config.autostart {
            let _ = autorun(&app, old.autostart);
        }
        return Err(e);
    }
    if changed {
        if let Some(key) = previous {
            let _ = app.global_shortcut().unregister(key);
        }
    }
    *st.config.lock().unwrap() = config.clone();
    if old.width != config.width || old.side != config.side {
        window::reposition(&app);
    }
    if old.images != config.images
        || old.sensitive != config.sensitive
        || old.enabled("clipboard") != config.enabled("clipboard")
    {
        crate::clipboard::privacy_changed(&app);
    }
    if old.sample() != config.sample() || old.interval != config.interval {
        s.monitor.wake();
    }
    window::timer(&app);
    let _ = app.emit("config", config);
    Ok(())
}
#[tauri::command]
pub async fn open_settings(app: AppHandle) -> Result<()> {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(
        &app,
        "settings",
        tauri::WebviewUrl::App("index.html".into()),
    )
    .title("Layer 设置")
    .decorations(false)
    .inner_size(440., 660.)
    .min_inner_size(360., 420.)
    .center()
    .build()
    .map_err(|_| "设置窗口打开失败")?;
    Ok(())
}
