use super::*;
use crate::settings::atomic_write;
use serde::{Deserialize, Serialize};
use std::path::Path;

const MIN_HEIGHT: f64 = 180.0;

// Horizontal distance from the configured edge is stored in logical pixels.
// Vertical placement uses the ratio of free space above/below the panel.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Placement {
    height: f64,
    position: f64,
    #[serde(default)]
    inset: f64,
}

pub(super) fn px(dip: f64, dpi: u32) -> i32 {
    (dip * dpi as f64 / 96.0).round() as i32
}

impl Placement {
    pub(super) fn load(dir: &Path) -> Option<Self> {
        let bytes = std::fs::read(dir.join("window.json")).ok()?;
        let saved: Self = serde_json::from_slice(&bytes).ok()?;
        (saved.height.is_finite()
            && saved.height > 0.0
            && (0.0..=1.0).contains(&saved.position)
            && saved.inset.is_finite()
            && saved.inset >= 0.0)
            .then_some(saved)
    }
    fn from_rect(r: RECT, work: RECT, dpi: u32, left: bool) -> Self {
        let height = r.bottom - r.top;
        let free = work.bottom - work.top - height;
        Self {
            inset: (if left {
                r.left - work.left
            } else {
                work.right - r.right
            })
            .max(0) as f64
                * 96.0
                / dpi as f64,
            height: height as f64 * 96.0 / dpi as f64,
            position: if free > 0 {
                ((r.top - work.top) as f64 / free as f64).clamp(0.0, 1.0)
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
    let gap = saved
        .map_or(0, |p| px(p.inset, dpi))
        .min(work.right - work.left - w);
    let x = if left {
        work.left + gap
    } else {
        work.right - w - gap
    };
    let span = vertical_span(work, dpi, saved);
    RECT {
        left: x,
        top: span.start,
        right: x + w,
        bottom: span.end,
    }
}

// Use the same physical pixels for placement and the hidden edge trigger.
pub(super) fn vertical_span(
    work: RECT,
    dpi: u32,
    saved: Option<Placement>,
) -> std::ops::Range<i32> {
    let available = work.bottom - work.top;
    let min_height = px(MIN_HEIGHT, dpi).min(available);
    let (height, position) = match saved {
        None => (px(640.0, dpi).min(available - px(32.0, dpi)), 0.5),
        Some(p) => (px(p.height, dpi), p.position),
    };
    let h = height.clamp(min_height, available);
    let y = work.top + ((available - h) as f64 * position).round() as i32;
    y..y + h
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Top,
    Bottom,
    Width,
    Move,
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    start: RECT,
    work: RECT,
    dpi: u32,
    left: bool,
}
impl Drag {
    fn resized(&self, kind: Kind, dx: f64, dy: f64) -> RECT {
        let mut r = self.start;
        let work = self.work;
        let height = r.bottom - r.top;
        let width = r.right - r.left;
        let min = px(MIN_HEIGHT, self.dpi).min(height);
        let dy = px(dy, self.dpi);
        match kind {
            Kind::Top => {
                r.top = r
                    .top
                    .saturating_add(dy)
                    .clamp(work.top.min(r.top), r.bottom - min);
            }
            Kind::Bottom => {
                r.bottom = r
                    .bottom
                    .saturating_add(dy)
                    .clamp(r.top + min, work.bottom.max(r.bottom));
            }
            Kind::Width => {
                // Add the pointer delta in logical units before rounding. At 125%
                // separately rounding a 430px width and a 2px drag gives 433px.
                let start = (width as f64 * 96.0 / self.dpi as f64).round();
                let target = start + if self.left { dx } else { -dx };
                let limit = if self.left {
                    work.right - r.left
                } else {
                    r.right - work.left
                };
                let size = px(target.round().clamp(280., 600.), self.dpi).min(limit.max(1));
                if self.left {
                    r.right = r.left + size;
                } else {
                    r.left = r.right - size;
                }
            }
            Kind::Move => {
                let dx = px(dx, self.dpi);
                let max_x = (work.right - width).max(work.left);
                let max_y = (work.bottom - height).max(work.top);
                let mut x = r.left.saturating_add(dx).clamp(work.left, max_x);
                let y = r.top.saturating_add(dy).clamp(work.top, max_y);
                let snap = px(12., self.dpi);
                if x - work.left <= snap {
                    x = work.left;
                } else if max_x - x <= snap {
                    x = max_x;
                }
                r = RECT {
                    left: x,
                    top: y,
                    right: x + width,
                    bottom: y + height,
                };
            }
        }
        r
    }

    fn side(&self, r: RECT) -> bool {
        let left = r.left - self.work.left;
        let right = self.work.right - r.right;
        if left == right {
            self.left
        } else {
            left < right
        }
    }
}

fn save(s: &Shared, placement: Placement) -> Result<()> {
    let mut current = s.panel.placement.lock().unwrap();
    atomic_write(
        &s.settings.dir.join("window.json"),
        &serde_json::to_vec(&placement).unwrap(),
    )?;
    *current = Some(placement);
    Ok(())
}

// Selecting a side in settings explicitly returns a floating panel to that edge.
pub(crate) fn dock(app: &AppHandle) -> Result<()> {
    let s = app.state::<Shared>();
    let saved = *s.panel.placement.lock().unwrap();
    if let Some(p) = saved.filter(|p| p.inset != 0.0) {
        save(&s, Placement { inset: 0.0, ..p })?;
    }
    Ok(())
}

// Calculate every frame from the starting physical rectangle. Only the last
// frame persists changes, and config edits go through the renderer's save queue.
#[tauri::command]
pub fn drag_panel(
    app: AppHandle,
    kind: Kind,
    dx: f64,
    dy: f64,
    done: bool,
) -> Result<Option<serde_json::Value>> {
    let s = app.state::<Shared>();
    let p = &s.panel;
    if !p.shown() || !dx.is_finite() || !dy.is_finite() {
        return Ok(None);
    }
    let mut current = RECT::default();
    if unsafe { GetWindowRect(p.handle(), &mut current) } == 0 {
        return Err("无法读取侧栏位置".into());
    }
    let drag = {
        let mut hover = p.hover.lock().unwrap();
        hover.outside = None;
        if hover.drag.is_none() {
            if dx == 0. && dy == 0. {
                return Ok(None);
            }
            let work = info(hover.monitor as HMONITOR)
                .ok_or("显示器已更改")?
                .rcWork;
            let dpi = unsafe { GetDpiForWindow(p.handle()) };
            hover.drag = Some(Drag {
                start: current,
                work,
                dpi: if dpi == 0 { 96 } else { dpi },
                left: s.config().side == "left",
            });
        }
        let drag = hover.drag.unwrap();
        if done {
            hover.drag = None;
        }
        drag
    };
    let r = drag.resized(kind, dx, dy);
    let coords = |v: RECT| (v.left, v.top, v.right, v.bottom);
    if coords(r) != coords(current) {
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
            return Err("无法调整侧栏位置或大小".into());
        }
    }
    if kind == Kind::Width && coords(r) != coords(drag.start) {
        let width = ((r.right - r.left) as f64 * 96.0 / drag.dpi as f64).round() as i32;
        return Ok(Some(serde_json::json!({"width": width.clamp(280, 600)})));
    }
    if !done || coords(r) == coords(drag.start) {
        return Ok(None);
    }
    let left = if kind == Kind::Move {
        drag.side(r)
    } else {
        drag.left
    };
    save(&s, Placement::from_rect(r, drag.work, drag.dpi, left))?;
    if left != drag.left {
        return Ok(Some(
            serde_json::json!({"side": if left { "left" } else { "right" }}),
        ));
    }
    Ok(None)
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
            left: false,
        };
        let upper = drag.resized(Kind::Top, 0., 100.0);
        assert_eq!((upper.top, upper.bottom), (70, 880));
        let lower = drag.resized(Kind::Bottom, 0., -100.0);
        assert_eq!((lower.top, lower.bottom), (-80, 730));
        assert_eq!(drag.resized(Kind::Top, 0., -800.0).top, WORK.top);
        assert_eq!(drag.resized(Kind::Bottom, 0., 800.0).bottom, WORK.bottom);
        assert_eq!(
            drag.resized(Kind::Bottom, 0., -800.0).bottom,
            start.top + 270
        );
        assert_eq!(drag.resized(Kind::Top, 0., 800.0).top, start.bottom - 270);
    }
    #[test]
    fn move_snap_and_width_track_the_inner_edge() {
        let start = geometry(WORK, 120, 360, false, None);
        let drag = Drag {
            start,
            work: WORK,
            dpi: 120,
            left: false,
        };
        let wider = drag.resized(Kind::Width, -100., 50.);
        assert_eq!((wider.right, wider.left, wider.top), (0, -575, start.top));
        assert_eq!(drag.resized(Kind::Width, 800., 0.).left, -350);
        assert_eq!(drag.resized(Kind::Width, -800., 0.).left, -750);
        let floating = drag.resized(Kind::Move, -950., 42.);
        assert!(drag.side(floating));
        let saved = Placement::from_rect(floating, WORK, 120, true);
        let result = geometry(WORK, 120, 360, true, Some(saved));
        assert_eq!((result.left, result.top), (floating.left, floating.top));
        let left = Drag {
            start: floating,
            left: true,
            ..drag
        };
        let moved = left.resized(Kind::Move, -220., -999.);
        assert_eq!((moved.left, moved.top), (WORK.left, WORK.top));
        let resized = left.resized(Kind::Width, 40., 0.);
        assert_eq!(
            (resized.left, resized.right),
            (floating.left, floating.right + 50)
        );
        let old: Placement = serde_json::from_str(r#"{"height":555,"position":0.3}"#).unwrap();
        assert_eq!(geometry(WORK, 120, 360, false, Some(old)).right, WORK.right);
    }
    #[test]
    fn fractional_dpi_width_has_no_rounding_drift() {
        for dpi in [96, 120, 144, 168] {
            for left in [true, false] {
                for width in 281..600 {
                    let start = geometry(WORK, dpi, width, left, None);
                    let drag = Drag {
                        start,
                        work: WORK,
                        dpi,
                        left,
                    };
                    let dx = if left { 1. } else { -1. };
                    let wider = drag.resized(Kind::Width, dx, 0.);
                    assert_eq!(wider.right - wider.left, px((width + 1) as f64, dpi));
                    let back = Drag {
                        start: wider,
                        ..drag
                    }
                    .resized(Kind::Width, -dx, 0.);
                    assert_eq!((back.left, back.right), (start.left, start.right));
                }
            }
        }
    }
    #[test]
    fn edge_span_follows_moved_and_resized_panel() {
        for dpi in [96, 120, 144, 168] {
            for left in [true, false] {
                let initial = geometry(WORK, dpi, 354, left, None);
                let moved = RECT {
                    top: 15,
                    bottom: 513,
                    ..initial
                };
                let shorter = RECT {
                    top: 110,
                    bottom: 450,
                    ..moved
                };
                for rect in [initial, moved, shorter] {
                    let saved = Placement::from_rect(rect, WORK, dpi, left);
                    let span = vertical_span(WORK, dpi, Some(saved));
                    assert!(!span.contains(&(rect.top - 1)));
                    assert!(span.contains(&rect.top));
                    assert!(span.contains(&(rect.bottom - 1)));
                    assert!(!span.contains(&rect.bottom));
                }
            }
        }
    }

    #[test]
    fn saved_geometry_roundtrips_and_fits_short_screens() {
        let rect = RECT {
            top: -12,
            bottom: 835,
            ..WORK
        };
        let saved = Placement::from_rect(rect, WORK, 120, true);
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
