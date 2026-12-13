//! Native events run on the window thread. No invisible input window or global mouse hook.
pub mod geometry;
pub mod preview;
use crate::{settings::Config, Result, Shared};
use std::{
    mem::size_of,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::DataExchange::*,
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};

static APP: OnceLock<AppHandle> = OnceLock::new();
const EDGE: usize = 0x4151;
const CLOSE: usize = 0x4152;
const REFRESH: usize = 0x4153;
#[derive(Default)]
struct Hover {
    drag: Option<geometry::Drag>,
    edge: Option<(isize, Instant)>,
    outside: Option<Instant>,
    blocked: bool,
    monitor: isize,
}
#[derive(Default)]
pub struct Panel {
    pub hwnd: isize,
    pub visible: AtomicBool,
    pub pinned: AtomicBool,
    pub ready: AtomicBool,
    pub suspended: AtomicBool,
    busy: AtomicBool,
    pending_settings: AtomicBool,
    preview: OnceLock<isize>,
    transition: AtomicU32,
    placement: Mutex<Option<geometry::Placement>>,
    hover: Mutex<Hover>,
}
impl Panel {
    pub fn shown(&self) -> bool {
        self.visible.load(Relaxed)
    }
    pub fn fixed(&self) -> bool {
        self.pinned.load(Relaxed)
    }
    pub fn handle(&self) -> HWND {
        self.hwnd as HWND
    }
}
pub fn install(a: &AppHandle) -> Result<()> {
    let s = a.state::<Shared>();
    *s.panel.placement.lock().unwrap() = geometry::Placement::load(&s.settings.dir);
    let h = s.panel.handle();
    APP.set(a.clone()).map_err(|_| "窗口重复初始化")?;
    unsafe {
        if SetWindowSubclass(h, Some(messages), 1, 0) == 0 {
            return Err("无法监听系统事件".into());
        }
        // The translucent, rounded WebView surface owns the entire animation.
        // A separate DWM backdrop would remain visible behind transparent pixels.
        for (attribute, value) in [
            (DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE),
            (DWMWA_TRANSITIONS_FORCEDISABLED, 1),
        ] {
            DwmSetWindowAttribute(h, attribute as u32, &value as *const i32 as _, 4);
        }
    }
    crate::clipboard::subscribe(a);
    Ok(())
}
// SetTimer, KillTimer and repositioning must execute on the HWND owner thread.
fn on_ui(a: &AppHandle, task: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = a.clone();
    let _ = a.run_on_main_thread(move || task(&app));
}
pub fn timer(a: &AppHandle) {
    on_ui(a, update_timer);
}
fn update_timer(a: &AppHandle) {
    let s = a.state::<Shared>();
    let p = &s.panel;
    let needed = p.ready.load(Relaxed)
        && !p.suspended.load(Relaxed)
        && if p.shown() {
            !p.fixed() && !p.busy.load(Relaxed)
        } else {
            s.settings.config.lock().unwrap().edge
        };
    unsafe {
        if needed {
            SetTimer(p.handle(), EDGE, 64, None);
        } else {
            KillTimer(p.handle(), EDGE);
        }
    }
}
unsafe extern "system" fn messages(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    if let Some(a) = APP.get() {
        let s = a.state::<Shared>();
        match msg {
            WM_TIMER if w == EDGE => {
                tick(a);
                return 0;
            }
            WM_TIMER if w == CLOSE => {
                KillTimer(h, CLOSE);
                if !s.panel.shown() {
                    ShowWindow(h, SW_HIDE);
                }
                return 0;
            }
            WM_TIMER if w == REFRESH => {
                KillTimer(h, REFRESH);
                crate::refresh_tray(a);
                reposition(a);
                return 0;
            }
            WM_CLIPBOARDUPDATE => {
                if GetClipboardOwner() != h {
                    s.clips.notify(GetClipboardSequenceNumber());
                }
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE | WM_THEMECHANGED => {
                SetTimer(h, REFRESH, 120, None);
            }
            WM_POWERBROADCAST => {
                let sleeping = w == 4;
                if sleeping || matches!(w, 7 | 18) {
                    s.panel.suspended.store(sleeping, Relaxed);
                    timer(a);
                    s.monitor.wake();
                    if !sleeping {
                        SetTimer(h, REFRESH, 220, None);
                    }
                }
            }
            WM_NCDESTROY => {
                RemoveClipboardFormatListener(h);
                RemoveWindowSubclass(h, Some(messages), id);
            }
            _ => {}
        }
    }
    DefSubclassProc(h, msg, w, l)
}
fn cursor() -> Option<POINT> {
    let mut pt = POINT::default();
    (unsafe { GetCursorPos(&mut pt) } != 0).then_some(pt)
}
fn monitor(pt: POINT) -> HMONITOR {
    unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) }
}
fn info(m: HMONITOR) -> Option<MONITORINFO> {
    let mut value = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(m, &mut value) } != 0).then_some(value)
}
fn monitor_dpi(m: HMONITOR) -> u32 {
    let (mut x, mut y) = (96, 96);
    if unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) } < 0 || x == 0 {
        96
    } else {
        x
    }
}
fn place(p: &Panel, m: HMONITOR, c: &Config) {
    preview::hide(p);
    let Some(i) = info(m) else { return };
    unsafe {
        let r = geometry::geometry(
            i.rcWork,
            monitor_dpi(m),
            c.width,
            c.side == "left",
            *p.placement.lock().unwrap(),
        );
        p.hover.lock().unwrap().monitor = m as isize;
        SetWindowPos(
            p.handle(),
            HWND_TOPMOST,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}
pub fn reposition(a: &AppHandle) {
    on_ui(a, adjust);
}
fn adjust(a: &AppHandle) {
    let s = a.state::<Shared>();
    let p = &s.panel;
    if !p.shown() {
        return;
    }
    let m = p.hover.lock().unwrap().monitor as HMONITOR;
    let m = if info(m).is_some() {
        m
    } else {
        unsafe { MonitorFromWindow(p.handle(), MONITOR_DEFAULTTONEAREST) }
    };
    place(p, m, &s.config())
}
fn at_edge(p: &Panel, pt: POINT, left: bool) -> Option<HMONITOR> {
    let m = monitor(pt);
    let i = info(m)?;
    let r = i.rcMonitor;
    let x = if left { r.left } else { r.right - 1 };
    if (pt.x - x).abs() > 1 {
        return None;
    }
    let span = geometry::vertical_span(i.rcWork, monitor_dpi(m), *p.placement.lock().unwrap());
    if !span.contains(&pt.y) {
        return None;
    }
    // Ignore shared seams without excluding exposed portions of a staggered monitor.
    let next = POINT {
        x: if left { x - 1 } else { x + 1 },
        y: pt.y,
    };
    unsafe {
        MonitorFromPoint(next, MONITOR_DEFAULTTONULL)
            .is_null()
            .then_some(m)
    }
}
fn tick(a: &AppHandle) {
    let s = a.state::<Shared>();
    let p = &s.panel;
    if !p.ready.load(Relaxed) || p.suspended.load(Relaxed) {
        return;
    }
    let Some(pt) = cursor() else { return };
    let (left, edge, open, close) = {
        let c = s.settings.config.lock().unwrap();
        (c.side == "left", c.edge, c.open_delay, c.close_delay)
    };
    let now = Instant::now();
    let mut hover = p.hover.lock().unwrap();
    if !p.shown() {
        if !edge {
            return;
        }
        if let Some(m) = at_edge(p, pt, left) {
            if hover.blocked {
                return;
            }
            let t = hover.edge.get_or_insert((m as isize, now));
            if t.0 != m as isize {
                *t = (m as isize, now)
            }
            if t.1.elapsed() >= Duration::from_millis(open) {
                drop(hover);
                show(a, false);
            }
        } else {
            hover.edge = None;
            hover.blocked = false;
        }
    } else {
        let mut r = RECT::default();
        unsafe {
            GetWindowRect(p.handle(), &mut r);
        }
        if p.fixed()
            || p.busy.load(Relaxed)
            || hover.drag.is_some()
            || at_edge(p, pt, left) == Some(hover.monitor as HMONITOR)
            || (pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom)
        {
            hover.outside = None;
        } else if hover.outside.get_or_insert(now).elapsed() >= Duration::from_millis(close) {
            drop(hover);
            hide(a);
        }
    }
}
pub fn show(a: &AppHandle, focus: bool) {
    on_ui(a, move |app| reveal(app, focus));
}
pub fn show_settings(a: &AppHandle) {
    on_ui(a, |app| {
        app.state::<Shared>()
            .panel
            .pending_settings
            .store(true, Relaxed);
        reveal(app, true);
    })
}
fn reveal(a: &AppHandle, focus: bool) {
    let s = a.state::<Shared>();
    let p = &s.panel;
    let m = monitor(cursor().unwrap_or_default());
    unsafe {
        KillTimer(p.handle(), CLOSE);
    }
    p.hover.lock().unwrap().outside = None;
    p.transition.fetch_add(1, Relaxed);
    p.visible.store(true, Relaxed);
    place(p, m, &s.config());
    if focus {
        unsafe {
            SetForegroundWindow(p.handle());
        }
        if let Some(w) = a.get_webview_window("main") {
            let _ = w.set_focus();
        }
    }
    let settings = p.ready.load(Relaxed) && p.pending_settings.swap(false, Relaxed);
    if settings {
        p.busy.store(true, Relaxed);
    }
    let _ = a.emit_to(
        "main",
        "visibility",
        serde_json::json!({"visible":true,"focus":focus && !settings,"settings":settings}),
    );
    s.monitor.wake();
    timer(a)
}
pub fn hide(a: &AppHandle) {
    on_ui(a, conceal);
}
fn conceal(a: &AppHandle) {
    let s = a.state::<Shared>();
    let p = &s.panel;
    if !p.visible.swap(false, Relaxed) {
        return;
    }
    p.busy.store(false, Relaxed);
    preview::hide(p);
    p.pending_settings.store(false, Relaxed);
    *p.hover.lock().unwrap() = Hover {
        blocked: cursor()
            .and_then(|pt| at_edge(p, pt, s.config().side == "left"))
            .is_some(),
        ..Default::default()
    };
    let transition = p.transition.fetch_add(1, Relaxed).wrapping_add(1);
    let _ = a.emit_to(
        "main",
        "visibility",
        serde_json::json!({"visible":false,"focus":false,"transition":transition}),
    );
    unsafe {
        // Safety net for a suspended or unresponsive renderer.
        SetTimer(p.handle(), CLOSE, 400, None);
    }
    s.monitor.wake();
    timer(a)
}
#[tauri::command]
pub fn finish_hide(app: AppHandle, transition: u32) {
    on_ui(&app, move |a| {
        let s = a.state::<Shared>();
        let p = &s.panel;
        if !p.shown() && p.transition.load(Relaxed) == transition {
            unsafe {
                KillTimer(p.handle(), CLOSE);
                ShowWindow(p.handle(), SW_HIDE);
            }
        }
    });
}
pub fn toggle(a: &AppHandle) {
    if a.state::<Shared>().panel.shown() {
        hide(a)
    } else {
        show(a, true)
    }
}
#[tauri::command]
pub fn toggle_pin(app: AppHandle) {
    let s = app.state::<Shared>();
    let value = !s.panel.pinned.fetch_xor(true, Relaxed);
    let _ = app.emit_to("main", "pinned", value);
    timer(&app);
}
#[tauri::command]
pub fn set_busy(app: AppHandle, busy: bool) {
    let s = app.state::<Shared>();
    s.panel.busy.store(busy && s.panel.shown(), Relaxed);
    s.panel.hover.lock().unwrap().outside = None;
    timer(&app)
}
#[tauri::command]
pub fn ready(app: AppHandle) {
    let s = app.state::<Shared>();
    s.panel.ready.store(true, Relaxed);
    timer(&app);
    if s.panel.shown() {
        show(&app, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposed_edge_only_triggers_between_panel_top_and_bottom() {
        let m = monitor(POINT::default());
        let display = info(m).unwrap();
        let dpi = monitor_dpi(m);
        let panel = Panel::default();
        for left in [true, false] {
            let x = if left {
                display.rcMonitor.left
            } else {
                display.rcMonitor.right - 1
            };
            for saved in [
                None,
                serde_json::from_str(r#"{"height":240,"position":0.75,"inset":30}"#).unwrap(),
            ] {
                *panel.placement.lock().unwrap() = saved;
                let r = geometry::geometry(display.rcWork, dpi, 354, left, saved);
                for y in [
                    r.top - 1,
                    r.top,
                    (r.top + r.bottom) / 2,
                    r.bottom - 1,
                    r.bottom,
                ] {
                    if !(display.rcMonitor.top..display.rcMonitor.bottom).contains(&y) {
                        continue;
                    }
                    let adjacent = POINT {
                        x: if left { x - 1 } else { x + 1 },
                        y,
                    };
                    let exposed =
                        unsafe { MonitorFromPoint(adjacent, MONITOR_DEFAULTTONULL) }.is_null();
                    assert_eq!(
                        at_edge(&panel, POINT { x, y }, left).is_some(),
                        exposed && (r.top..r.bottom).contains(&y)
                    );
                }
            }
        }
    }
}
