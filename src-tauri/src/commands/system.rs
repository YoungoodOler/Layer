use super::*;
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::Com::*,
};
use windows_sys::Win32::System::{Power::SetSuspendState, Shutdown::LockWorkStation};
pub const LIST: &[Entry] = &[
    cmd(&["lock"], No, true, |_, _| {
        check(unsafe { LockWorkStation() != 0 })
    }),
    cmd(&["sleep"], No, true, |_, _| suspend()),
    cmd(&["shutdown"], No, true, |_, _| shutdown("/s")).confirm("确定立即关闭电脑？请先保存文件。"),
    cmd(&["reboot"], No, true, |_, _| shutdown("/r")).confirm("确定立即重启电脑？请先保存文件。"),
    cmd(&["volume", "vol"], Need, false, |_, arg| {
        audio(Some(level(arg)?))
    }),
    cmd(&["mute"], No, false, |_, _| audio(None)),
    cmd(&["display off"], No, true, |a, _| {
        check(unsafe {
            PostMessageW(
                a.state::<Shared>().panel.handle(),
                WM_SYSCOMMAND,
                SC_MONITORPOWER as usize,
                2,
            ) != 0
        })
    }),
    cmd(&["taskmgr", "tm"], No, true, |_, _| {
        open_path(&system32().join("Taskmgr.exe"))
    }),
    cmd(&["terminal", "wt"], No, true, |_, _| terminal()),
    cmd(&["settings", "set"], No, true, |_, _| open("ms-settings:")),
    cmd(&["explorer", "exp"], No, true, |_, _| {
        open_path(&root().join("explorer.exe"))
    }),
    cmd(&["downloads", "dl"], No, true, |a, _| {
        open_path(&a.path().download_dir().map_err(|_| "未找到下载目录")?)
    }),
    cmd(&["desktop", "desk"], No, true, |a, _| {
        open_path(&a.path().desktop_dir().map_err(|_| "未找到桌面目录")?)
    }),
];
fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
}
pub(super) fn system32() -> PathBuf {
    root().join("System32")
}
fn terminal() -> Result<()> {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        let wt = PathBuf::from(dir).join(r"Microsoft\WindowsApps\wt.exe");
        if Command::new(wt).spawn().is_ok() {
            return Ok(());
        }
    }
    Command::new(system32().join("cmd.exe"))
        .creation_flags(0x00000010)
        .spawn()
        .map(|_| ())
        .map_err(|_| "无法打开终端".into())
}
// Temporarily enable only the local sleep privilege, then restore the prior state.
fn suspend() -> Result<()> {
    use windows_sys::Win32::{Foundation::*, Security::*, System::Threading::*};
    unsafe {
        let mut token = null_mut();
        let mut luid = LUID::default();
        if LookupPrivilegeValueW(null(), SE_SHUTDOWN_NAME, &mut luid) == 0
            || OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            ) == 0
        {
            return Err("无法获取睡眠权限".into());
        }
        let requested = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let mut previous = TOKEN_PRIVILEGES::default();
        let mut length = 0;
        let enabled = AdjustTokenPrivileges(
            token,
            0,
            &requested,
            std::mem::size_of_val(&previous) as u32,
            &mut previous,
            &mut length,
        ) != 0
            && GetLastError() == ERROR_SUCCESS;
        let ok = enabled && SetSuspendState(false, false, false);
        if enabled && previous.PrivilegeCount != 0 {
            AdjustTokenPrivileges(token, 0, &previous, 0, null_mut(), null_mut());
        }
        CloseHandle(token);
        check(ok)
    }
}
fn shutdown(mode: &str) -> Result<()> {
    let status = Command::new(system32().join("shutdown.exe"))
        .args([mode, "/t", "0"])
        .creation_flags(0x08000000)
        .status()
        .map_err(|_| "电源操作失败")?;
    check(status.success())
}
fn check(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err("系统拒绝了此操作".into())
    }
}
fn level(arg: &str) -> Result<u8> {
    arg.trim_end()
        .parse::<u8>()
        .ok()
        .filter(|v| *v <= 100)
        .ok_or_else(|| "音量应为 0–100 的整数".into())
}
fn audio(level: Option<u8>) -> Result<()> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_MULTITHREADED);
        let result = (|| -> windows::core::Result<()> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let endpoint = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let volume: IAudioEndpointVolume = endpoint.Activate(CLSCTX_ALL, None)?;
            match level {
                Some(v) => volume.SetMasterVolumeLevelScalar(v as f32 / 100., null()),
                None => volume.SetMute(!volume.GetMute()?.as_bool(), null()),
            }
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result.map_err(|_| "无法访问默认音频设备".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume() {
        assert_eq!(level("0"), Ok(0));
        assert_eq!(level("100"), Ok(100));
        for v in ["-1", "101", "23 & dir", "2.0"] {
            assert!(level(v).is_err())
        }
    }
}
