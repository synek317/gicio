use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// A moment, in Unix milliseconds (what the UI's `Date` takes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(u64);

impl Timestamp {
    pub fn now() -> Self {
        Self::of(SystemTime::now()).unwrap_or(Self(0))
    }

    /// When the file (or directory) was made, where the file system tells; links not followed.
    pub fn created(path: &Path) -> Option<Self> {
        Self::of(std::fs::symlink_metadata(path).ok()?.created().ok()?)
    }

    /// When the file (or directory) last changed; links not followed.
    pub fn modified(path: &Path) -> Option<Self> {
        Self::of(std::fs::symlink_metadata(path).ok()?.modified().ok()?)
    }

    fn of(time: SystemTime) -> Option<Self> {
        Some(Self(time.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64))
    }

    pub fn millis(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_file_times_and_serializes_as_millis() {
        let file = std::env::temp_dir().join(format!("gicio-test-timestamp-{}", std::process::id()));
        std::fs::write(&file, "x").unwrap();
        let (before, modified) = (Timestamp::now(), Timestamp::modified(&file).unwrap());
        assert!(modified <= before && before.millis() - modified.millis() < 60_000);
        assert!(Timestamp::modified(&file.with_extension("missing")).is_none());
        assert_eq!(serde_json::to_string(&Timestamp(1_700_000_000_000)).unwrap(), "1700000000000");
        std::fs::remove_file(&file).unwrap();
    }
}
