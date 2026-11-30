//! What scanning gicio's directories found, before it is measured and checked.

use super::item::Location;
use super::request_key::{HomeEntry, RequestKey};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct Found {
    /// By `RequestKey::id`: the old and the new place of one request come together.
    pub requests: BTreeMap<String, FoundRequest>,
    pub clones: Vec<(PathBuf, Location)>,
}

#[derive(Debug)]
pub struct FoundRequest {
    pub key: RequestKey,
    /// Review copies, `~/.gicio` first.
    pub copies: Vec<(PathBuf, Location)>,
    pub progress: Option<PathBuf>,
    pub set_aside: Vec<PathBuf>,
}

impl Found {
    fn request(&mut self, key: RequestKey) -> &mut FoundRequest {
        self.requests.entry(key.id()).or_insert_with(|| FoundRequest { key, copies: Vec::new(), progress: None, set_aside: Vec::new() })
    }

    pub fn add_home(&mut self, key: RequestKey, entry: HomeEntry, path: PathBuf) {
        let request = self.request(key);
        match entry {
            HomeEntry::ReviewCopy => request.copies.insert(0, (path, Location::Home)),
            HomeEntry::Progress => request.progress = Some(path),
            HomeEntry::SetAside => request.set_aside.push(path),
        }
    }

    pub fn add_legacy_copy(&mut self, key: RequestKey, path: PathBuf) {
        self.request(key).copies.push((path, Location::Legacy));
    }
}
