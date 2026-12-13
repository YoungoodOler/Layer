use crate::{settings::atomic_write, Result, Shared};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Manager};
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
    fn save(&self, updated: String) -> Result<()> {
        let mut text = self.text.lock().unwrap();
        if *text != updated {
            atomic_write(&self.path, updated.as_bytes())?;
            *text = updated;
        }
        Ok(())
    }
}
#[tauri::command]
pub async fn save_note(app: AppHandle, text: String) -> Result<()> {
    app.state::<Shared>().notes.save(text)
}
