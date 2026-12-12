// This is the only machine-specific command configuration.
pub const CODE: &str = r"D:\Microsoft VS Code\Code.exe";
pub const CPP: &str = r"D:\媒体\资料\code\CPP";
pub const BLOG: &str = r"D:\youngkx";
pub const LAYER: &str = concat!(env!("CARGO_MANIFEST_DIR"), r"\..");
pub const CODE_ARGS: &[&str] = &["--new-window"];
pub const BLOG_DEV: &[&str] = &["/d", "/k", "npm.cmd run dev"];
pub const LAYER_DEV: &[&str] = &[
    "-NoProfile",
    "-ExecutionPolicy",
    "RemoteSigned",
    "-File",
    r".\scripts\layer.ps1",
    "dev",
];
