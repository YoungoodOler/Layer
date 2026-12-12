use super::*;
use projects::*;
use std::{os::windows::process::CommandExt, process::Command};
pub const LIST: &[Entry] = &[
    cmd(&["code"], No, true, |_, _| code(None)),
    cmd(&["cpp"], No, true, |_, _| code(Some(CPP))),
    cmd(&["blog src"], No, true, |_, _| code(Some(BLOG))),
    cmd(&["blog dev"], No, true, |_, _| {
        launch(BLOG, "cmd.exe", BLOG_DEV)
    }),
    cmd(&["layer src"], No, true, |_, _| code(Some(LAYER))),
    cmd(&["layer dev"], No, true, |a, _| {
        if cfg!(debug_assertions) {
            return Err("已在开发模式中".into());
        }
        launch(LAYER, r"WindowsPowerShell\v1.0\powershell.exe", LAYER_DEV)?;
        // Release the single-instance lock so the dev build can show its own WebView.
        a.exit(0);
        Ok(())
    }),
    cmd(&["study"], No, true, |_, _| {
        code(Some(CPP))?;
        open("https://www.luogu.com.cn/")
    }),
];
fn code(dir: Option<&str>) -> Result<()> {
    if dir.is_some_and(|d| !Path::new(d).is_dir()) {
        return Err("项目路径不存在".into());
    }
    Command::new(CODE)
        .args(CODE_ARGS)
        .args(dir)
        .spawn()
        .map(|_| ())
        .map_err(|_| "无法打开 VS Code".into())
}
fn launch(dir: &str, program: &str, args: &[&str]) -> Result<()> {
    if !Path::new(dir).join("package.json").is_file() {
        return Err("未找到项目".into());
    }
    Command::new(system::system32().join(program))
        .args(args)
        .current_dir(dir)
        .creation_flags(0x00000010)
        .spawn()
        .map(|_| ())
        .map_err(|_| "启动开发环境失败".into())
}
