use crate::Shared;
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
    ptr::{null, null_mut},
    sync::{
        atomic::Ordering::Relaxed,
        mpsc::{sync_channel, Receiver, SyncSender},
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Graphics::Dxgi::*;
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::{
        Performance::*,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::GetSystemTimes,
    },
};

pub struct Monitor(SyncSender<()>);
impl Monitor {
    pub fn new() -> (Self, Receiver<()>) {
        let (tx, rx) = sync_channel(1);
        (Self(tx), rx)
    }
    pub fn wake(&self) {
        let _ = self.0.try_send(());
    }
}
fn cpu_times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let time = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    Some((time(idle), time(kernel) + time(user)))
}
fn load((idle, total): (u64, u64), (i, t): (u64, u64)) -> Option<u32> {
    let elapsed = t.checked_sub(total)?;
    let used = elapsed.checked_sub(i.checked_sub(idle)?)?;
    (elapsed > 0).then(|| ((used as f64 / elapsed as f64) * 100.).round() as u32)
}
fn ram() -> Option<u32> {
    let mut mem = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as _,
        ..Default::default()
    };
    (unsafe { GlobalMemoryStatusEx(&mut mem) } != 0).then_some(mem.dwMemoryLoad)
}
// Match the PDH instance LUID to a real hardware adapter. Ignore software,
// remote and indirect virtual displays. One number = busiest hardware engine.
fn adapters() -> Option<HashSet<(u32, u32)>> {
    let mut ids = HashSet::new();
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        for index in 0..64 {
            let Ok(adapter) = factory.EnumAdapters1(index) else {
                break;
            };
            let Ok(d) = adapter.GetDesc1() else { continue };
            let name = String::from_utf16_lossy(&d.Description).to_ascii_lowercase();
            if d.Flags & 3 == 0
                && !name.contains("virtual display")
                && !name.contains("indirect display")
            {
                ids.insert((d.AdapterLuid.HighPart as u32, d.AdapterLuid.LowPart));
            }
        }
    }
    (!ids.is_empty()).then_some(ids)
}
fn engine<'a>(name: &'a str, ids: &HashSet<(u32, u32)>) -> Option<&'a str> {
    let (_, tail) = name.split_once("_luid_")?;
    let (hi, rest) = tail.split_once('_')?;
    let (lo, _) = rest.split_once('_')?;
    let hex = |s: &str| u32::from_str_radix(s.strip_prefix("0x")?, 16).ok();
    let (key, _) = tail.split_once("_engtype_")?;
    (ids.contains(&(hex(hi)?, hex(lo)?)) && key.contains("_eng_")).then_some(key)
}
struct Gpu {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    ids: HashSet<(u32, u32)>,
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}
impl Gpu {
    fn new() -> Option<Self> {
        unsafe {
            let ids = adapters()?;
            let mut query = null_mut();
            if PdhOpenQueryW(null(), 0, &mut query) != 0 {
                return None;
            }
            let mut g = Self {
                query,
                counter: null_mut(),
                ids,
            };
            let name = crate::wide(r"\GPU Engine(*)\Utilization Percentage");
            if PdhAddEnglishCounterW(query, name.as_ptr(), 0, &mut g.counter) != 0
                || PdhCollectQueryData(query) != 0
            {
                return None;
            }
            Some(g)
        }
    }
    fn read(&self) -> Option<u32> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0, 0);
            if PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                null_mut(),
            ) != PDH_MORE_DATA
                || bytes > 16 * 1024 * 1024
            {
                return None;
            }
            // The returned array and its variable-length names live in this same aligned buffer.
            let mut buf = vec![0u64; (bytes as usize).div_ceil(8)];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                items,
            ) != 0
            {
                return None;
            }
            let mut sums = HashMap::<String, f64>::new();
            for item in std::slice::from_raw_parts(items, count as usize) {
                if item.FmtValue.CStatus > 1 || item.szName.is_null() {
                    continue;
                }
                let value = item.FmtValue.Anonymous.doubleValue;
                if !value.is_finite() || value < 0. {
                    continue;
                }
                let name = windows::core::PCWSTR(item.szName).to_string().ok()?;
                if let Some(key) = engine(&name, &self.ids) {
                    *sums.entry(key.into()).or_default() += value;
                }
            }
            sums.into_values()
                .reduce(f64::max)
                .map(|v| v.round().min(100.) as u32)
        }
    }
}
pub fn start(app: AppHandle, rx: Receiver<()>) {
    std::thread::spawn(move || {
        let s = app.state::<Shared>();
        while rx.recv().is_ok() {
            let c = s.config();
            if !s.panel.shown() || s.panel.suspended.load(Relaxed) || !c.enabled("system") {
                continue;
            }
            let emit = |cpu: Option<u32>, gpu: Option<u32>| {
                let _ = app.emit_to(
                    "main",
                    "metrics",
                    serde_json::json!({"cpu":cpu,"ram":ram(),"gpu":gpu}),
                );
            };
            let mut last = cpu_times();
            emit(None, None);
            let mut gpu = Gpu::new();
            let mut failures = 0;
            loop {
                if rx.recv_timeout(Duration::from_secs(c.interval)).is_ok() {
                    s.monitor.wake();
                    break;
                }
                if !s.panel.shown() || s.panel.suspended.load(Relaxed) {
                    break;
                }
                let next = cpu_times();
                let cpu = last.zip(next).and_then(|(a, b)| load(a, b));
                last = next;
                let used = gpu.as_ref().and_then(Gpu::read);
                if used.is_none() {
                    failures += 1;
                    if failures >= 5 {
                        gpu = Gpu::new();
                        failures = 0;
                    }
                } else {
                    failures = 0
                }
                emit(cpu, used);
            }
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_and_gpu() {
        assert_eq!(load((30, 100), (55, 200)), Some(75));
        assert_eq!(load((30, 100), (30, 100)), None);
        let ids = HashSet::from([(0, 12)]);
        let a = "pid_1_luid_0x00000000_0x0000000C_phys_0_eng_3_engtype_3D";
        assert_eq!(engine(a, &ids), engine(&a.replace("pid_1", "pid_42"), &ids));
        assert!(engine(a, &ids).is_some());
        assert!(engine(a, &HashSet::new()).is_none());
    }
    #[test]
    fn local_counters() {
        assert!(ram().is_some());
        let cpu = cpu_times().unwrap();
        let g = Gpu::new();
        std::thread::sleep(Duration::from_millis(600));
        println!(
            "CPU={:?} GPU={:?} RAM={:?}",
            load(cpu, cpu_times().unwrap()),
            g.as_ref().and_then(Gpu::read),
            ram()
        );
    }
}
