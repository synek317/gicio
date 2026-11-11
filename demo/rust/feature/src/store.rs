use crate::bookmark::{Bookmark, BookmarkId};
use crate::line::{format_line, parse_line};
use crate::tag::Tag;
use crate::title::Title;
use crate::url::Url;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

/// `$SHELF_FILE`, or `~/.config/shelf/bookmarks.tsv`.
pub fn default_path() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("SHELF_FILE") {
        return Ok(p.into());
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("cannot find the home directory")?;
    Ok(PathBuf::from(home).join(".config").join("shelf").join("bookmarks.tsv"))
}

/// The bookmarks file, loaded into memory.
pub struct Store {
    path: PathBuf,
    bookmarks: Vec<Bookmark>,
}

impl Store {
    /// Loads the file; a missing file is an empty collection.
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        let bookmarks = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .map(|(i, l)| parse_line(l).map_err(|e| format!("{}:{}: {e}", path.display(), i + 1)))
            .collect::<Result<_, _>>()?;
        Ok(Self { path, bookmarks })
    }

    pub fn all(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    pub fn add(&mut self, url: Url, title: Title, tags: Vec<Tag>) -> BookmarkId {
        let id = self
            .bookmarks
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(BookmarkId::FIRST, BookmarkId::next);
        self.bookmarks.push(Bookmark { id, url, title, tags });
        id
    }

    pub fn remove(&mut self, id: BookmarkId) -> Result<(), String> {
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.id != id);
        if self.bookmarks.len() == before {
            return Err(format!("no bookmark #{id}"));
        }
        Ok(())
    }

    /// Writes a temporary file next to the real one, then renames it, so a crash never leaves half a file.
    pub fn save(&self) -> Result<(), String> {
        if let Some(dir) = self.path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let text: String = self.bookmarks.iter().map(|b| format_line(b) + "\n").collect();
        let tmp = self.path.with_extension("tsv.tmp");
        fs::write(&tmp, text).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
        fs::rename(&tmp, &self.path).map_err(|e| format!("cannot replace {}: {e}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("shelf-test-{}-{name}.tsv", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn add_save_and_load_again() {
        let path = temp_file("roundtrip");
        let mut store = Store::open(path.clone()).unwrap();
        let first = store.add(
            Url::parse("https://docs.rs").unwrap(),
            Title::new("Docs").unwrap(),
            vec![],
        );
        let second = store.add(
            Url::parse("https://crates.io").unwrap(),
            Title::new("Crates").unwrap(),
            vec![Tag::new("rust").unwrap()],
        );
        assert_eq!(second, first.next());
        store.save().unwrap();

        let loaded = Store::open(path.clone()).unwrap();
        assert_eq!(loaded.all(), store.all());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn removing_a_missing_bookmark_fails() {
        let mut store = Store::open(temp_file("remove")).unwrap();
        assert!(store.remove(BookmarkId::FIRST).is_err());
    }
}
