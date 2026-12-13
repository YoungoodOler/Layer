//! One owned, non-activating popup. It displays only a cached thumbnail and
//! never expands the sidebar's input region or creates another WebView.
use super::{geometry::px, *};
use image::RgbaImage;
use std::ptr::{null, null_mut};

pub(super) fn hide(panel: &Panel) {
    if let Some(&h) = panel.preview.get() {
        unsafe {
            ShowWindow(h as HWND, SW_HIDE);
        }
    }
}

fn popup(panel: &Panel) -> Result<HWND> {
    if let Some(&h) = panel.preview.get() {
        return Ok(h as HWND);
    }
    // Windows destroys this owned window together with the main window.
    let h = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
            crate::wide("STATIC").as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            panel.handle(),
            null_mut(),
            null_mut(),
            null(),
        )
    };
    if h.is_null() {
        return Err("无法打开图片预览".into());
    }
    let _ = panel.preview.set(h as isize);
    Ok(h)
}

struct Layout {
    origin: POINT,
    size: SIZE,
    padding: i32,
}

fn layout(
    work: RECT,
    panel: RECT,
    left: bool,
    dpi: u32,
    center: f64,
    (w, h): (u32, u32),
) -> Option<Layout> {
    let gap = px(10., dpi);
    let padding = px(6., dpi);
    let room = if left {
        work.right - panel.right
    } else {
        panel.left - work.left
    };
    let max_w = (room - gap - 2 * padding).min(px(300., dpi));
    let max_h = (work.bottom - work.top - 2 * padding).min(px(200., dpi));
    if max_w < 1 || max_h < 1 || w == 0 || h == 0 {
        return None;
    }
    let scale = (max_w as f64 / w as f64).min(max_h as f64 / h as f64);
    let cx = (w as f64 * scale).round().max(1.) as i32 + 2 * padding;
    let cy = (h as f64 * scale).round().max(1.) as i32 + 2 * padding;
    let x = if left {
        panel.right + gap
    } else {
        panel.left - gap - cx
    };
    let row = panel.top + px(center, dpi).clamp(0, panel.bottom - panel.top);
    let y = (row - cy / 2).clamp(work.top, work.bottom - cy);
    Some(Layout {
        origin: POINT { x, y },
        size: SIZE { cx, cy },
        padding,
    })
}

// UpdateLayeredWindow takes premultiplied BGRA pixels in a top-down DIB.
fn render(img: &RgbaImage, layout: &Layout, light: bool) -> Vec<u8> {
    let SIZE { cx, cy } = layout.size;
    let pad = layout.padding;
    let w = cx - 2 * pad;
    let h = cy - 2 * pad;
    let scaled = image::imageops::resize(
        img,
        w as u32,
        h as u32,
        image::imageops::FilterType::Triangle,
    );
    let paper: [u8; 3] = if light { [249, 249, 250] } else { [28, 29, 32] };
    let line = if light { [198, 199, 201] } else { [82, 83, 87] };
    let mut pixels = Vec::with_capacity((cx * cy * 4) as usize);
    let radius = (pad * 2).min(cx / 2).min(cy / 2);
    for y in 0..cy {
        for x in 0..cx {
            let dx = x.min(cx - x - 1);
            let dy = y.min(cy - y - 1);
            let d2 = (radius - dx).max(0).pow(2) + (radius - dy).max(0).pow(2);
            if d2 > radius * radius {
                pixels.extend_from_slice(&[0; 4]);
                continue;
            }
            let mut color = if d2 > (radius - 1).pow(2) {
                line
            } else {
                paper
            };
            if dx >= pad && dy >= pad {
                let p = scaled.get_pixel((x - pad) as u32, (y - pad) as u32);
                let a = p[3] as u16;
                for c in 0..3 {
                    color[c] = ((p[c] as u16 * a + paper[c] as u16 * (255 - a)) / 255) as u8;
                }
            }
            pixels.extend_from_slice(&[color[2], color[1], color[0], 255]);
        }
    }
    pixels
}

fn draw(h: HWND, layout: &Layout, pixels: &[u8]) -> Result<()> {
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = layout.size.cx;
    bmi.bmiHeader.biHeight = -layout.size.cy;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let mut bits = null_mut();
    assert_eq!(pixels.len(), (layout.size.cx * layout.size.cy * 4) as usize);
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err("无法创建预览画布".into());
        }
        let bitmap = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            DeleteDC(dc);
            return Err("无法创建预览位图".into());
        }
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast(), pixels.len());
        let previous = SelectObject(dc, bitmap);
        let ok = UpdateLayeredWindow(
            h,
            null_mut(),
            &layout.origin,
            &layout.size,
            dc,
            &POINT::default(),
            0,
            &blend,
            ULW_ALPHA,
        );
        SelectObject(dc, previous);
        DeleteObject(bitmap);
        DeleteDC(dc);
        if ok == 0 {
            return Err("无法显示预览图片".into());
        }
        ShowWindow(h, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

#[tauri::command]
pub fn preview_clip(
    state: tauri::State<'_, Shared>,
    id: Option<u64>,
    center: f64,
    light: bool,
) -> Result<()> {
    let panel = &state.panel;
    hide(panel);
    let Some(id) = id else { return Ok(()) };
    if !panel.shown() || !center.is_finite() {
        return Ok(());
    }
    let Some(img) = state.clips.history.lock().unwrap().thumbnail(id) else {
        return Ok(());
    };
    let mut r = RECT::default();
    let h = panel.handle();
    if unsafe { GetWindowRect(h, &mut r) } == 0 {
        return Ok(());
    }
    let m = unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) };
    let Some(work) = info(m).map(|i| i.rcWork) else {
        return Ok(());
    };
    let dpi = unsafe { GetDpiForWindow(h) };
    let left = state.config().side == "left";
    if let Some(bounds) = layout(work, r, left, dpi, center, img.dimensions()) {
        draw(popup(panel)?, &bounds, &render(&img, &bounds, light))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligned_outside_on_both_sides() {
        let work = RECT {
            left: -1920,
            top: -50,
            right: 0,
            bottom: 1000,
        };
        for left in [true, false] {
            let r = geometry::geometry(work, 144, 360, left, None);
            let bounds = layout(work, r, left, 144, 300., (480, 320)).unwrap();
            assert_eq!(bounds.origin.y + bounds.size.cy / 2, r.top + 450);
            if left {
                assert_eq!(bounds.origin.x, r.right + 15);
            } else {
                assert_eq!(bounds.origin.x + bounds.size.cx, r.left - 15);
            }
            let top = layout(work, r, left, 144, 0., (12, 320)).unwrap();
            assert_eq!(top.origin.y, work.top);
            let bottom = layout(work, r, left, 144, 640., (12, 320)).unwrap();
            assert_eq!(bottom.origin.y + bottom.size.cy, work.bottom);
        }
    }
    #[test]
    fn popup_bitmap_and_transparency() {
        let img = RgbaImage::from_pixel(100, 50, image::Rgba([250, 40, 12, 255]));
        let bounds = Layout {
            origin: POINT::default(),
            size: SIZE { cx: 112, cy: 62 },
            padding: 6,
        };
        let pixels = render(&img, &bounds, false);
        assert_eq!(&pixels[..4], &[0; 4]);
        let offset = (112 * 20 + 8) * 4;
        assert_eq!(&pixels[offset..offset + 4], &[12, 40, 250, 255]);
    }
}
