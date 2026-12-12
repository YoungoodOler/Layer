use super::*;
use crate::settings::atomic_write;
use serde::{Deserialize, Serialize};
use std::path::Path;

const MIN_HEIGHT: f64 = 180.0;

// Store a logical height and the division of free space above/below the panel.
// This also preserves a top or bottom anchor across changes of DPI or work area.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Placement {
    height: f64,
    position: f64,
}

fn px(dip: f64, dpi: u32) -> i32 {
    (dip * dpi as f64 / 96.0).round() as i32
}

impl Placement {
    pub(super) fn load(dir: &Path) -> Option<Self> {
        let bytes = std::fs::read(dir.join("window.json")).ok()?;
        let saved: Self = serde_json::from_slice(&bytes).ok()?;
        (saved.height.is_finite() && saved.height > 0.0 && (0.0..=1.0).contains(&saved.position))
            .then_some(saved)
    }
    fn from_rect(r: RECT, work: RECT, dpi: u32) -> Self {
        let height = r.bottom - r.top;
        let free = work.bottom - work.top - height;
        Self {
            height: height as f64 * 96.0 / dpi as f64,
            position: if free > 0 {
                (r.top - work.top) as f64 / free as f64
            } else {
                0.5
            },
        }
    }
}

pub(super) fn geometry(
    work: RECT,
    dpi: u32,
    width: i32,
    left: bool,
    saved: Option<Placement>,
) -> RECT {
    let w = px(width as f64, dpi).min(work.right - work.left);
    let x = if left { work.left } else { work.right - w };
    let available = work.bottom - work.top;
    let min_height = px(MIN_HEIGHT, dpi).min(available);
    let (height, position) = match saved {
        None => (px(640.0, dpi).min(available - px(32.0, dpi)), 0.5),
        Some(p) => (px(p.height, dpi), p.position),
    };
    let h = height.clamp(min_height, available);
    let y = work.top + ((available - h) as f64 * position).round() as i32;
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    start: RECT,
    work: RECT,
    dpi: u32,
}
impl Drag {
    fn resized(&self, top: bool, delta: f64) -> RECT {
        let mut r = self.start;
        let min = px(MIN_HEIGHT, self.dpi).min(r.bottom - r.top);
        let dy = px(delta, self.dpi);
        if top {
            r.top = r
                .top
                .saturating_add(dy)
                .clamp(self.work.top, r.bottom - min);
        } else {
            r.bottom = r
                .bottom
                .saturating_add(dy)
                .clamp(r.top + min, self.work.bottom);
        }
        r
    }
}

// Only the active edge moves. Always compute from the original physical rect,
// avoiding cumulative rounding and position drift during a long drag.
#[tauri::command]
pub fn resize_panel(app: AppHandle, top: bool, delta: f64, done: bool) -> Result<()> {
    let s = app.state::<Shared>();
    let p = &s.panel;
    if !p.shown() || !delta.is_finite() {
        return Ok(());
    }
    let mut current = RECT::default();
    if unsafe { GetWindowRect(p.handle(), &mut current) } == 0 {
        return Err("无法读取侧栏位置".into());
    }
    let drag = {
        let mut hover = p.hover.lock().unwrap();
        hover.outside = None;
        if hover.drag.is_none() {
            let work = info(hover.monitor as HMONITOR)
                .ok_or("显示器已更改")?
                .rcWork;
            let dpi = unsafe { GetDpiForWindow(p.handle()) };
            hover.drag = Some(Drag {
                start: current,
                work,
                dpi: if dpi == 0 { 96 } else { dpi },
            });
        }
        let drag = hover.drag.unwrap();
        if done {
            hover.drag = None;
        }
        drag
    };
    let r = drag.resized(top, delta);
    if (r.top, r.bottom) != (current.top, current.bottom) {
        let ok = unsafe {
            SetWindowPos(
                p.handle(),
                std::ptr::null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
            )
        };
        if ok == 0 {
            p.hover.lock().unwrap().drag = None;
            return Err("无法调整侧栏高度".into());
        }
    }
    if done && (r.top, r.bottom) != (drag.start.top, drag.start.bottom) {
        let placement = Placement::from_rect(r, drag.work, drag.dpi);
        *p.placement.lock().unwrap() = Some(placement);
        atomic_write(
            &s.settings.dir.join("window.json"),
            &serde_json::to_vec(&placement).unwrap(),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const WORK: RECT = RECT {
        left: -1920,
        top: -200,
        right: 0,
        bottom: 1000,
    };

    #[test]
    fn centered_default_and_physical_edges() {
        let start = geometry(WORK, 144, 340, false, None);
        assert_eq!((start.left, start.top, start.bottom), (-510, -80, 880));
        let drag = Drag {
            start,
            work: WORK,
            dpi: 144,
        };
        let upper = drag.resized(true, 100.0);
        assert_eq!((upper.top, upper.bottom), (70, 880));
        let lower = drag.resized(false, -100.0);
        assert_eq!((lower.top, lower.bottom), (-80, 730));
        assert_eq!(drag.resized(true, -800.0).top, WORK.top);
        assert_eq!(drag.resized(false, 800.0).bottom, WORK.bottom);
        assert_eq!(drag.resized(false, -800.0).bottom, start.top + 270);
        assert_eq!(drag.resized(true, 800.0).top, start.bottom - 270);
    }
    #[test]
    fn saved_geometry_roundtrips_and_fits_short_screens() {
        let rect = RECT {
            top: -12,
            bottom: 835,
            ..WORK
        };
        let saved = Placement::from_rect(rect, WORK, 120);
        let json = serde_json::to_vec(&saved).unwrap();
        let result = geometry(WORK, 120, 340, true, serde_json::from_slice(&json).unwrap());
        assert_eq!(
            (result.top, result.bottom, result.left, result.right),
            (-12, 835, -1920, -1495)
        );
        let short = RECT {
            top: 120,
            bottom: 330,
            ..WORK
        };
        let r = geometry(short, 144, 340, false, Some(saved));
        assert_eq!((r.top, r.bottom), (120, 330));
        let other = geometry(WORK, 96, 340, false, Some(saved));
        assert_eq!(other.bottom - other.top, 678);
    }
}
