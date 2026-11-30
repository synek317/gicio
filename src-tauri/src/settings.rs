//! App-wide settings (settings window), stored as JSON in `~/.gicio` (see [`SettingsFile`]). The
//! backend only interprets the AI instructions; everything else belongs to the UI.

use gicio_core::ai::ExtraInstructions;
use gicio_core::skip::{SkipFilter, DEFAULT_SKIP_PATTERNS};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use crate::settings_file::SettingsFile;
use std::sync::Mutex;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default)]
    pub ai_instructions: ExtraInstructions,
    /// Leave lock files and generated code out of AI planning, reviews and summaries.
    #[serde(default = "yes")]
    pub skip_low_value: bool,
    #[serde(default = "default_skip_patterns")]
    pub skip_patterns: Vec<String>,
    #[serde(flatten)]
    pub ui: Map<String, Value>,
}

fn yes() -> bool {
    true
}

fn default_skip_patterns() -> Vec<String> {
    DEFAULT_SKIP_PATTERNS.iter().map(|s| s.to_string()).collect()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { ai_instructions: ExtraInstructions::default(), skip_low_value: true, skip_patterns: default_skip_patterns(), ui: Map::new() }
    }
}

#[derive(Default)]
pub struct SettingsStore {
    current: Mutex<AppSettings>,
}

impl SettingsStore {
    /// The saved settings: from `~/.gicio`, else from where older versions kept them.
    pub fn load(&self, app: &AppHandle) {
        let files = [SettingsFile::current(app).ok(), SettingsFile::legacy(app)];
        let loaded = files.iter().flatten().find_map(|f| f.read()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        *self.current.lock().unwrap() = loaded;
    }

    pub fn get(&self) -> AppSettings {
        self.current.lock().unwrap().clone()
    }

    pub fn save(&self, app: &AppHandle, s: AppSettings) -> Result<(), String> {
        SettingsFile::current(app)?.write(&serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?)?;
        *self.current.lock().unwrap() = s;
        Ok(())
    }

    pub fn skip_filter(&self) -> SkipFilter {
        let s = self.current.lock().unwrap();
        SkipFilter::new(s.skip_low_value, &s.skip_patterns)
    }

    pub fn instructions(&self) -> ExtraInstructions {
        self.current.lock().unwrap().ai_instructions.clone()
    }
}
