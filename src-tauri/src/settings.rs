//! App-wide settings (settings window), stored as JSON in `~/.gicio` (see [`SettingsFile`]). The
//! backend only interprets the AI instructions; everything else belongs to the UI.

use gicio_core::ai::ExtraInstructions;
use gicio_core::skip::{SkipFilter, DEFAULT_SKIP_PATTERNS};
use gicio_core::tools::{CommandName, ProjectCommand};
use serde::{Deserialize, Deserializer, Serialize};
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
    /// The reviewer's own commands (tests, linters) offered in Tools.
    #[serde(default = "ProjectCommand::defaults", deserialize_with = "valid_commands")]
    pub commands: Vec<ProjectCommand>,
    #[serde(flatten)]
    pub ui: Map<String, Value>,
}

fn yes() -> bool {
    true
}

fn default_skip_patterns() -> Vec<String> {
    DEFAULT_SKIP_PATTERNS.iter().map(|s| s.to_string()).collect()
}

/// The commands that make sense; a broken one (no name, nothing to run) is dropped rather than
/// costing the reviewer all their settings.
fn valid_commands<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ProjectCommand>, D::Error> {
    let raw = Vec::<Value>::deserialize(d)?;
    Ok(raw.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { ai_instructions: ExtraInstructions::default(), skip_low_value: true, skip_patterns: default_skip_patterns(), commands: ProjectCommand::defaults(), ui: Map::new() }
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

    pub fn command(&self, name: &CommandName) -> Option<ProjectCommand> {
        self.current.lock().unwrap().commands.iter().find(|c| &c.name == name).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_settings_get_the_preset_commands() {
        let s: AppSettings = serde_json::from_str(r#"{"aiInstructions":"x"}"#).unwrap();
        assert_eq!(s.commands, ProjectCommand::defaults());
    }

    #[test]
    fn a_broken_command_costs_only_itself() {
        let s: AppSettings = serde_json::from_str(r#"{"skipPatterns":["a"],"commands":[{"name":"","run":"x"},{"name":"lint","run":"ruff check ."}]}"#).unwrap();
        assert_eq!(s.commands.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["lint"]);
        assert_eq!(s.skip_patterns, ["a"]);
    }
}
