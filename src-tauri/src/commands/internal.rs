use super::*;
use crate::{clipboard, notes};
pub const LIST: &[Entry] = &[
    Entry {
        names: &["math"],
        args: Need,
        hide: false,
        confirm: None,
        run: Handler::Query(math::calculate),
    },
    cmd(&["note clear"], No, false, |a, _| notes::change(a, None))
        .confirm("确定清空便签？此操作无法撤销。"),
    cmd(&["note"], Need, false, |a, t| notes::change(a, Some(t))),
    cmd(&["clip clear"], No, false, |a, _| {
        clipboard::manage(a, None)
    }),
    cmd(&["clip pause"], No, false, |a, _| {
        clipboard::manage(a, Some(true))
    }),
    cmd(&["clip resume"], No, false, |a, _| {
        clipboard::manage(a, Some(false))
    }),
    cmd(&["clip"], Need, false, |a, t| {
        let n = t
            .trim_end()
            .parse::<usize>()
            .ok()
            .filter(|v| (1..=5).contains(v))
            .ok_or("记录编号应为 1–5")?;
        clipboard::copy(a, None, n - 1)
    }),
    cmd(&["pin"], No, false, |a, _| {
        window::pin(a);
        Ok(())
    }),
    cmd(&["hide"], No, false, |a, _| {
        window::hide(a);
        Ok(())
    }),
    cmd(&["exit"], No, false, |a, _| {
        a.exit(0);
        Ok(())
    }),
];
