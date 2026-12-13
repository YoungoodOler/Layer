mod dev;
mod math;
mod projects;
mod system;
mod web;
use crate::{wide, window, Result, Shared};
use std::path::Path;
use std::ptr::{null, null_mut};
use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::*};

// Every entry accepts only the untouched tail after the longest matching name.
struct Entry {
    names: &'static [&'static str],
    args: Args,
    hide: bool,
    confirm: Option<&'static str>,
    run: Handler,
}
enum Handler {
    Action(fn(&AppHandle, &str) -> Result<()>),
    Query(fn(&str) -> Result<String>),
}
#[derive(Clone, Copy)]
enum Args {
    None,
    Required,
    Optional,
}
use Args::{None as No, Optional as Opt, Required as Need};
const fn cmd(
    names: &'static [&'static str],
    args: Args,
    hide: bool,
    run: fn(&AppHandle, &str) -> Result<()>,
) -> Entry {
    Entry {
        names,
        args,
        hide,
        confirm: None,
        run: Handler::Action(run),
    }
}
impl Entry {
    const fn confirm(mut self, prompt: &'static str) -> Self {
        self.confirm = Some(prompt);
        self
    }
}
fn matches<'a>(input: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = input.trim_start();
    for word in name.split_whitespace() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        if !word.eq_ignore_ascii_case(&rest[..end]) {
            return None;
        }
        rest = rest[end..].trim_start();
    }
    Some(rest)
}
fn parse(input: &str) -> Result<(&'static Entry, &str)> {
    let (entry, tail, _) = [web::LIST, system::LIST, dev::LIST, math::LIST]
        .into_iter()
        .flatten()
        .flat_map(|e| {
            e.names
                .iter()
                .filter_map(move |name| matches(input, name).map(|rest| (e, rest, name.len())))
        })
        .max_by_key(|v| v.2)
        .ok_or("未知指令")?;
    match entry.args {
        No if !tail.is_empty() => Err("此指令不接受参数".into()),
        Need if tail.is_empty() => Err("缺少指令参数".into()),
        _ => Ok((entry, tail)),
    }
}
fn open(target: &str) -> Result<()> {
    if target.contains('\0') {
        return Err("无效地址".into());
    }
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(target).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("无法打开，请检查默认应用或路径".into())
    } else {
        Ok(())
    }
}
fn open_path(target: &Path) -> Result<()> {
    if !target.exists() {
        return Err("目标路径不存在".into());
    }
    open(&target.to_string_lossy())
}
fn confirm(a: &AppHandle, prompt: &str) -> bool {
    unsafe {
        MessageBoxW(
            a.state::<Shared>().panel.handle(),
            wide(prompt).as_ptr(),
            wide("Layer").as_ptr(),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
        ) == IDYES
    }
}
#[tauri::command]
pub async fn execute(app: AppHandle, input: String) -> Result<Option<String>> {
    tauri::async_runtime::spawn_blocking(move || {
        let (entry, args) = parse(&input)?;
        if entry.confirm.is_some_and(|q| !confirm(&app, q)) {
            return Err("已取消".into());
        }
        let output = match entry.run {
            Handler::Action(run) => {
                run(&app, args)?;
                None
            }
            Handler::Query(run) => Some(run(args)?),
        };
        if entry.hide && !app.state::<Shared>().panel.fixed() {
            window::hide(&app)
        }
        Ok(output)
    })
    .await
    .map_err(|_| "指令执行失败")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math_command() {
        let (entry, args) = parse("  MaTh   (2 + 3) * 4  ").unwrap();
        let Handler::Query(run) = entry.run else {
            panic!()
        };
        assert!(!entry.hide);
        assert_eq!(run(args).unwrap(), "20");
        assert!(parse("math  ").is_err());
        assert!(parse("maths 1").is_err());
    }

    #[test]
    fn parser() {
        assert_eq!(parse(" BlOg   dEV  ").unwrap().0.names[0], "blog dev");
        assert_eq!(parse("Gg   AbC  Case ! ").unwrap().1, "AbC  Case ! ");
        assert!(parse("lgXYZ").is_err());
        assert!(parse("blog dev -evil").is_err());
        assert!(parse("cmd /c echo").is_err());
        assert!(parse("gg").is_err());
        for key in ["shutdown", "reboot"] {
            assert!(parse(key).unwrap().0.confirm.is_some());
        }
        assert_eq!(parse("VOL 67").unwrap().0.names[0], "volume");
    }

    #[test]
    fn removed_commands_are_unknown() {
        for input in [
            "note hello",
            "note clear",
            "clip 1",
            "clip pause",
            "clip resume",
            "clip clear",
            "pin",
            "hide",
            "exit",
        ] {
            assert_eq!(parse(input).err().as_deref(), Some("未知指令"), "{input}");
        }
    }

    #[test]
    fn system_shortcuts() {
        for (name, alias) in [
            ("explorer", "exp"),
            ("downloads", "dl"),
            ("desktop", "desk"),
            ("taskmgr", "tm"),
            ("terminal", "wt"),
            ("settings", "set"),
        ] {
            let entry = parse(name).unwrap().0;
            assert_eq!(entry.names[0], name);
            assert_eq!(parse(alias).unwrap().0.names, entry.names);
            assert!(parse(&format!("{alias} extra")).is_err());
        }
    }
}
