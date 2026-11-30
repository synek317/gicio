//! Where the app-wide settings live: `~/.gicio/settings.json`, next to everything else gicio keeps.
//! Versions before kept them in the app's config directory (`~/Library/Application Support/…` on
//! macOS); that file is still read until the settings are saved in the new place.

use crate::commands::pull_request::gicio_home;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "settings.json";

/// A settings file, by its absolute path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsFile(PathBuf);

impl SettingsFile {
    pub fn new(path: PathBuf) -> Result<Self, String> {
        if !path.is_absolute() {
            return Err(format!("settings file must have an absolute path: {}", path.display()));
        }
        Ok(Self(path))
    }

    /// `settings.json` in gicio's own directory.
    pub fn current(app: &AppHandle) -> Result<Self, String> {
        Self::new(gicio_home(app).map_err(|e| e.to_string())?.path().join(FILE_NAME))
    }

    /// Where versions before `~/.gicio` saved the settings.
    pub fn legacy(app: &AppHandle) -> Option<Self> {
        app.path().app_config_dir().ok().and_then(|d| Self::new(d.join(FILE_NAME)).ok())
    }

    /// The file's bytes; `None` when it does not exist or cannot be read.
    pub fn read(&self) -> Option<Vec<u8>> {
        std::fs::read(&self.0).ok()
    }

    /// Replaces the file in one step (a temporary file renamed over it), so it is never left half
    /// written. Errors name the file, since that is what to look at.
    pub fn write(&self, bytes: &[u8]) -> Result<(), String> {
        let fail = |what: &str, e: std::io::Error| format!("could not {what} {}: {e}", self.0.display());
        if let Some(dir) = self.0.parent() {
            std::fs::create_dir_all(dir).map_err(|e| fail("create the directory of", e))?;
        }
        let tmp = self.0.with_extension("json.tmp");
        std::fs::write(&tmp, bytes).map_err(|e| fail("write", e))?;
        std::fs::rename(&tmp, &self.0).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            fail("replace", e)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-settings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn writes_creating_the_directory_and_reads_back() {
        let dir = temp_dir("write");
        let file = SettingsFile::new(dir.join("nested").join(FILE_NAME)).unwrap();
        file.write(b"{\"a\":1}").unwrap();
        file.write(b"{\"a\":2}").unwrap();
        assert_eq!(file.read().unwrap(), b"{\"a\":2}");
        assert!(!dir.join("nested").join("settings.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_write_names_the_file() {
        let dir = temp_dir("fail");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("not-a-dir");
        std::fs::write(&blocker, b"").unwrap();
        let file = SettingsFile::new(blocker.join(FILE_NAME)).unwrap();
        let err = file.write(b"{}").unwrap_err();
        assert!(err.contains("not-a-dir"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn needs_an_absolute_path() {
        assert!(SettingsFile::new(PathBuf::from("settings.json")).is_err());
    }
}
