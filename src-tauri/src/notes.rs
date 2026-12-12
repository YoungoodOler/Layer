use crate::{settings::atomic_write, Result, Shared};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Emitter, Manager};
pub struct Notes {
    pub text: Mutex<String>,
    path: PathBuf,
}
impl Notes {
    pub fn load(path: PathBuf) -> std::io::Result<Self> {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        Ok(Self {
            text: Mutex::new(text),
            path,
        })
    }
    fn edit(&self, f: impl FnOnce(&mut String)) -> Result<String> {
        let mut text = self.text.lock().unwrap();
        let mut updated = text.clone();
        f(&mut updated);
        if *text != updated {
            atomic_write(&self.path, updated.as_bytes())?;
            *text = updated;
        }
        Ok(text.clone())
    }
}
#[tauri::command]
pub async fn save_note(app: AppHandle, text: String) -> Result<()> {
    app.state::<Shared>().notes.edit(|v| *v = text).map(|_| ())
}
pub fn change(app: &AppHandle, addition: Option<&str>) -> Result<()> {
    let content = app.state::<Shared>().notes.edit(|v| match addition {
        Some(line) => {
            if !v.is_empty() && !v.ends_with('\n') {
                v.push('\n')
            }
            v.push_str(line)
        }
        None => v.clear(),
    })?;
    let _ = app.emit_to("main", "note", content);
    Ok(())
}
