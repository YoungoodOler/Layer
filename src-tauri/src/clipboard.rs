use crate::{wide, Result, Shared};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageFormat, ImageReader};
use std::{
    collections::VecDeque,
    io::Cursor,
    sync::{
        atomic::{AtomicU32, Ordering::SeqCst},
        mpsc::{sync_channel, Receiver, SyncSender},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, Memory::*},
};
const TEXT: u32 = 13;
const DIB: u32 = 8;
const DIB_V5: u32 = 17;
const MAX_IMAGE: usize = 64 * 1024 * 1024;

#[derive(Clone, serde::Serialize)]
pub struct Clip {
    id: u64,
    kind: &'static str,
    preview: String,
    #[serde(skip)]
    body: Arc<Body>,
}
#[derive(PartialEq, Eq)]
enum Body {
    Text(String),
    Image(Vec<u8>),
}
#[derive(Default)]
pub struct History {
    pub paused: bool,
    pub clips: VecDeque<Clip>,
    next: u64,
}
impl History {
    fn insert(&mut self, mut item: Clip) {
        self.clips.retain(|v| v.body != item.body);
        if item.id == 0 {
            self.next += 1;
            item.id = self.next;
        }
        self.clips.push_front(item);
        self.clips.truncate(5)
    }
    fn emit(&self, a: &AppHandle) {
        let _ = a.emit_to(
            "main",
            "clipboard",
            serde_json::json!({"paused":self.paused,"clips":self.clips}),
        );
    }
}
pub struct Clips {
    pub history: Mutex<History>,
    tx: SyncSender<()>,
    seq: AtomicU32,
    epoch: AtomicU32,
}
impl Clips {
    pub fn new() -> (Self, Receiver<()>) {
        let (tx, rx) = sync_channel(1);
        (
            Self {
                history: Mutex::default(),
                tx,
                seq: AtomicU32::new(0),
                epoch: AtomicU32::new(0),
            },
            rx,
        )
    }
    pub fn notify(&self, n: u32) {
        self.seq.store(n, SeqCst);
        let _ = self.tx.try_send(());
    }
    fn cancel(&self) {
        self.seq.store(0, SeqCst);
        self.epoch.fetch_add(1, SeqCst);
    }
}
pub fn subscribe(a: &AppHandle) {
    let s = a.state::<Shared>();
    let h = s.panel.handle();
    unsafe {
        RemoveClipboardFormatListener(h);
        if s.config().enabled("clipboard") && !s.clips.history.lock().unwrap().paused {
            AddClipboardFormatListener(h);
        }
    }
}
pub fn privacy_changed(a: &AppHandle) {
    let s = a.state::<Shared>();
    let c = s.config();
    let mut hist = s.clips.history.lock().unwrap();
    s.clips.cancel();
    hist.clips.retain(|item| {
        c.enabled("clipboard")
            && match item.body.as_ref() {
                Body::Text(t) => !c.sensitive || !sensitive(t),
                Body::Image(_) => c.images,
            }
    });
    hist.emit(a);
    drop(hist);
    subscribe(a)
}
pub fn manage(a: &AppHandle, pause: Option<bool>) -> Result<()> {
    let s = a.state::<Shared>();
    let mut hist = s.clips.history.lock().unwrap();
    s.clips.cancel();
    if let Some(v) = pause {
        hist.paused = v;
    } else {
        hist.clips.clear();
    }
    hist.emit(a);
    drop(hist);
    subscribe(a);
    Ok(())
}

struct Open;
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
fn open(h: HWND) -> Option<Open> {
    for ms in [0, 5, 12, 25, 45] {
        std::thread::sleep(Duration::from_millis(ms));
        if unsafe { OpenClipboard(h) } != 0 {
            return Some(Open);
        }
    }
    None
}
fn format(name: &str) -> u32 {
    unsafe { RegisterClipboardFormatW(wide(name).as_ptr()) }
}
fn available(id: u32) -> bool {
    id != 0 && unsafe { IsClipboardFormatAvailable(id) } != 0
}
fn read(id: u32, max: usize) -> Option<Vec<u8>> {
    unsafe {
        if !available(id) {
            return None;
        }
        let h = GetClipboardData(id);
        if h.is_null() {
            return None;
        }
        let n = GlobalSize(h);
        if n == 0 || n > max {
            return None;
        }
        let ptr = GlobalLock(h);
        if ptr.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(ptr.cast(), n).to_vec();
        GlobalUnlock(h);
        Some(bytes)
    }
}
fn sensitive(text: &str) -> bool {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    let digits = t
        .chars()
        .all(|c| c.is_ascii_digit() || c == ' ' || c == '-')
        && matches!(t.bytes().filter(u8::is_ascii_digit).count(),4..=8|13..=19);
    digits
        || [
            "password",
            "passwd",
            "密码",
            "验证码",
            "private key",
            "bearer ",
            "authorization:",
            "api_key",
            "api-key",
            "access_token",
            "secret=",
            "github_pat_",
            "ghp_",
            "sk-",
            "xoxb-",
            "akia",
        ]
        .iter()
        .any(|s| lower.contains(s))
        || ((12..=128).contains(&t.len())
            && !t.contains(char::is_whitespace)
            && !t.contains("://")
            && t.bytes().any(|b| b.is_ascii_uppercase())
            && t.bytes().any(|b| b.is_ascii_lowercase())
            && t.bytes().any(|b| b.is_ascii_digit())
            && t.bytes().any(|b| b.is_ascii_punctuation()))
}
fn text_clip(t: String) -> Clip {
    Clip {
        id: 0,
        kind: "text",
        preview: t.chars().take(240).collect(),
        body: Arc::new(Body::Text(t)),
    }
}
fn png(img: &DynamicImage) -> Option<Vec<u8>> {
    let mut out = Cursor::new(vec![]);
    img.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}
fn decode(bytes: &[u8], fmt: ImageFormat) -> Option<DynamicImage> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), fmt);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(MAX_IMAGE as u64);
    reader.limits(limits);
    reader.decode().ok()
}
fn bitmap(dib: &[u8]) -> Option<Vec<u8>> {
    let int = |i| Some(u32::from_le_bytes(dib.get(i..i + 4)?.try_into().ok()?));
    let size = int(0)?;
    if !matches!(size, 40 | 52 | 56 | 108 | 124) {
        return None;
    }
    let bpp = u16::from_le_bytes(dib.get(14..16)?.try_into().ok()?);
    let colors = match int(32)? {
        0 if bpp <= 8 => 1 << bpp,
        v => v,
    };
    let masks = if size == 40 && int(16)? == 3 { 12 } else { 0 };
    let offset = colors.checked_mul(4)?.checked_add(14 + size + masks)?;
    if offset as usize >= dib.len() + 14 {
        return None;
    }
    let mut file = b"BM".to_vec();
    file.extend(((dib.len() + 14) as u32).to_le_bytes());
    file.extend([0; 4]);
    file.extend(offset.to_le_bytes());
    file.extend(dib);
    Some(file)
}
fn capture(h: HWND, n: u32, images: bool, filter: bool) -> Option<Clip> {
    let guard = open(h)?;
    if n == 0 || unsafe { GetClipboardSequenceNumber() } != n || unsafe { GetClipboardOwner() } == h
    {
        return None;
    }
    if available(format("ExcludeClipboardContentFromMonitorProcessing"))
        || available(format("Clipboard Viewer Ignore"))
        || available(format(
            "ExcludeClipboardContentFromMonitorProcessingWithFormat",
        ))
    {
        return None;
    }
    let history = format("CanIncludeInClipboardHistory");
    if available(history) && read(history, 64)?.get(..4)? == [0, 0, 0, 0] {
        return None;
    }
    let png_id = format("PNG");
    if available(png_id) || available(DIB) || available(DIB_V5) {
        if !images {
            return None;
        }
        let (bytes, fmt) = if let Some(bytes) = read(png_id, MAX_IMAGE) {
            (bytes, ImageFormat::Png)
        } else {
            let bytes = read(DIB_V5, MAX_IMAGE).or_else(|| read(DIB, MAX_IMAGE))?;
            (bytes, ImageFormat::Bmp)
        };
        drop(guard);
        let img = if fmt == ImageFormat::Bmp {
            decode(&bitmap(&bytes)?, fmt)?
        } else {
            decode(&bytes, fmt)?
        };
        let thumb = png(&img.thumbnail(160, 80))?;
        let data = png(&img)?;
        if data.len() > 16 * 1024 * 1024 {
            return None;
        }
        return Some(Clip {
            id: 0,
            kind: "image",
            preview: format!("data:image/png;base64,{}", STANDARD.encode(thumb)),
            body: Arc::new(Body::Image(data)),
        });
    }
    let raw = read(TEXT, 2 * 1024 * 1024)?;
    drop(guard);
    decode_text(&raw, filter)
}
fn decode_text(raw: &[u8], filter: bool) -> Option<Clip> {
    let utf: Vec<_> = raw
        .chunks_exact(2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .take_while(|x| *x != 0)
        .collect();
    let text = String::from_utf16(&utf).ok()?;
    if text.trim().is_empty() || filter && sensitive(&text) {
        return None;
    }
    Some(text_clip(text))
}
pub fn start(a: AppHandle, rx: Receiver<()>) {
    std::thread::spawn(move || {
        let s = a.state::<Shared>();
        let clips = &s.clips;
        while rx.recv().is_ok() {
            let epoch = clips.epoch.load(SeqCst);
            let n = clips.seq.swap(0, SeqCst);
            let c = s.config();
            if n == 0 || !c.enabled("clipboard") || clips.history.lock().unwrap().paused {
                continue;
            }
            if let Some(item) = capture(s.panel.handle(), n, c.images, c.sensitive) {
                let mut hist = clips.history.lock().unwrap();
                if epoch == clips.epoch.load(SeqCst) && !hist.paused {
                    hist.insert(item);
                    hist.emit(&a);
                }
            }
        }
    });
}
struct Block(HGLOBAL);
impl Drop for Block {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GlobalFree(self.0);
            }
        }
    }
}
impl Block {
    fn alloc(data: &[u8]) -> Result<Self> {
        unsafe {
            let mem = Self(GlobalAlloc(GMEM_MOVEABLE, data.len()));
            if mem.0.is_null() {
                return Err("内存不足".into());
            }
            let p = GlobalLock(mem.0);
            if p.is_null() {
                return Err("内存不足".into());
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p.cast(), data.len());
            GlobalUnlock(mem.0);
            Ok(mem)
        }
    }
    fn set(mut self, id: u32) -> Result<()> {
        if unsafe { SetClipboardData(id, self.0) }.is_null() {
            return Err("剪贴板写入失败".into());
        }
        self.0 = std::ptr::null_mut();
        Ok(())
    }
}
fn prepare(body: &Body) -> Result<(u32, Block, Option<Block>)> {
    let (id, data, extra) = match body {
        Body::Text(t) => (
            TEXT,
            Block::alloc(
                &wide(t)
                    .into_iter()
                    .flat_map(u16::to_le_bytes)
                    .collect::<Vec<_>>(),
            )?,
            None,
        ),
        Body::Image(png) => {
            let img = decode(png, ImageFormat::Png).ok_or("图片读取失败")?;
            let mut out = Cursor::new(vec![]);
            img.write_to(&mut out, ImageFormat::Bmp)
                .map_err(|_| "图片转换失败")?;
            (
                DIB,
                Block::alloc(&out.get_ref()[14..])?,
                Some(Block::alloc(png)?),
            )
        }
    };
    Ok((id, data, extra))
}
fn publish(h: HWND, body: &Body) -> Result<()> {
    let (id, data, extra) = prepare(body)?;
    let _guard = open(h).ok_or("剪贴板正忙，请重试")?;
    if unsafe { EmptyClipboard() } == 0 {
        return Err("剪贴板不可用".into());
    }
    data.set(id)?;
    if let Some(png) = extra {
        let _ = png.set(format("PNG"));
    }
    if let Ok(mem) = Block::alloc(&[0; 4]) {
        let _ = mem.set(format("CanUploadToCloudClipboard"));
    }
    Ok(())
}
pub fn copy(a: &AppHandle, id: Option<u64>, index: usize) -> Result<()> {
    let s = a.state::<Shared>();
    let clip = {
        let hist = s.clips.history.lock().unwrap();
        if let Some(id) = id {
            hist.clips.iter().find(|v| v.id == id)
        } else {
            hist.clips.get(index)
        }
        .cloned()
        .ok_or("没有这条记录")?
    };
    publish(s.panel.handle(), &clip.body)?;
    let mut hist = s.clips.history.lock().unwrap();
    if !hist.paused && hist.clips.iter().any(|c| c.id == clip.id) {
        hist.insert(clip);
        hist.emit(a);
    }
    Ok(())
}
#[tauri::command]
pub async fn copy_clip(app: AppHandle, id: u64) -> Result<()> {
    copy(&app, Some(id), 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn bytes(block: &Block) -> Vec<u8> {
        unsafe {
            let ptr = GlobalLock(block.0);
            assert!(!ptr.is_null());
            let copy = std::slice::from_raw_parts(ptr.cast(), GlobalSize(block.0)).to_vec();
            GlobalUnlock(block.0);
            copy
        }
    }
    #[test]
    fn native_buffers() {
        let t = "甲乙 123 AbC\r\n#Code 📝";
        let (fmt, block, _) = prepare(&Body::Text(t.into())).unwrap();
        assert_eq!(fmt, TEXT);
        assert_eq!(decode_text(&bytes(&block), true).unwrap().preview, t);
        let (_, secret, _) = prepare(&Body::Text("123456".into())).unwrap();
        assert!(decode_text(&bytes(&secret), true).is_none());
        let mut img = DynamicImage::new_rgba8(11, 9);
        img.as_mut_rgba8()
            .unwrap()
            .put_pixel(4, 2, image::Rgba([100, 200, 32, 255]));
        let (fmt, dib, encoded) = prepare(&Body::Image(png(&img).unwrap())).unwrap();
        assert_eq!(fmt, DIB);
        assert_eq!(
            decode(&bytes(&encoded.unwrap()), ImageFormat::Png).unwrap(),
            img
        );
        let bmp = bitmap(&bytes(&dib)).unwrap();
        assert_eq!(
            decode(&bmp, ImageFormat::Bmp).unwrap().to_rgb8(),
            img.to_rgb8()
        );
    }
    #[test]
    fn history() {
        let mut h = History::default();
        for t in ["a", "b", "c", "d", "e", "f", "b"] {
            h.insert(text_clip(t.into()))
        }
        assert_eq!(
            h.clips
                .iter()
                .map(|c| c.preview.as_str())
                .collect::<Vec<_>>(),
            ["b", "f", "e", "d", "c"]
        );
        assert!(sensitive("验证码 1234"));
        assert!(sensitive("123456"));
        assert!(!sensitive("https://youngkx.cn/"));
    }
    #[test]
    fn image_roundtrip() {
        let img = DynamicImage::new_rgba8(100, 60);
        let mut b = Cursor::new(vec![]);
        img.write_to(&mut b, ImageFormat::Bmp).unwrap();
        let bmp = bitmap(&b.get_ref()[14..]).unwrap();
        let result = decode(&bmp, ImageFormat::Bmp).unwrap();
        assert_eq!(result.width(), 100);
        assert!(decode(&png(&result).unwrap(), ImageFormat::Png).is_some());
        assert!(bitmap(&[0; 18]).is_none());
    }
}

#[cfg(test)]
mod native_test;
