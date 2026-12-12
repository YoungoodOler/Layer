use super::*;
use url::Url;
pub const LIST: &[Entry] = &[
    cmd(&["lg", "luogu"], Opt, true, |_, arg| open(&luogu(arg)?)),
    cmd(&["gh", "github"], Opt, true, |_, arg| {
        if arg.is_empty() {
            open("https://github.com/")
        } else {
            search("https://github.com/search", "q", arg)
        }
    }),
    cmd(&["arxiv"], Need, true, |_, arg| {
        search("https://arxiv.org/search/?searchtype=all", "query", arg)
    }),
    cmd(&["scholar"], Need, true, |_, arg| {
        search("https://scholar.google.com/scholar", "q", arg)
    }),
    cmd(&["gg", "google"], Need, true, |_, arg| {
        search("https://www.google.com/search", "q", arg)
    }),
    cmd(&["blog"], No, true, |_, _| open("https://youngkx.cn/")),
    cmd(&["gpt", "chatgpt"], No, true, |_, _| {
        open("https://chatgpt.com/")
    }),
    cmd(&["claude"], No, true, |_, _| open("https://claude.ai/")),
];
fn luogu(arg: &str) -> Result<String> {
    let id = arg.trim_end();
    if id.is_empty() {
        return Ok("https://www.luogu.com.cn/".into());
    }
    if id.len() > 48
        || !id.starts_with(|c: char| c.is_ascii_alphabetic())
        || !id.bytes().any(|c| c.is_ascii_digit())
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("请输入有效题号，如 P1032".into());
    }
    Ok(format!("https://www.luogu.com.cn/problem/{id}"))
}
fn address(url: &str, key: &str, arg: &str) -> Result<String> {
    let mut u = Url::parse(url).map_err(|_| "无效地址")?;
    u.query_pairs_mut().append_pair(key, arg);
    Ok(u.into())
}
fn search(url: &str, key: &str, arg: &str) -> Result<()> {
    open(&address(url, key, arg)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urls() {
        assert!(luogu("../P1").is_err());
        assert!(luogu("P1032").unwrap().ends_with("/P1032"));
        let q = "C++ & 中文 #XY";
        let u = address("https://github.com/search", "q", q).unwrap();
        assert_eq!(Url::parse(&u).unwrap().query_pairs().next().unwrap().1, q);
    }
}
