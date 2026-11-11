use crate::title::Title;
use crate::url::Url;
use std::fmt;
use std::str::FromStr;

/// Number of a bookmark, as shown by `shelf list`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BookmarkId(u32);

impl BookmarkId {
    pub const FIRST: Self = Self(1);

    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

impl FromStr for BookmarkId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let s = s.trim().trim_start_matches('#');
        match s.parse() {
            Ok(0) | Err(_) => Err(format!("not a bookmark number: {s}")),
            Ok(n) => Ok(Self(n)),
        }
    }
}

impl fmt::Display for BookmarkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.0.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub id: BookmarkId,
    pub url: Url,
    pub title: Title,
}

impl fmt::Display for Bookmark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:<3} {}  <{}>", self.id, self.title, self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ids_with_or_without_hash() {
        assert_eq!("3".parse::<BookmarkId>().unwrap(), BookmarkId(3));
        assert_eq!("#12".parse::<BookmarkId>().unwrap(), BookmarkId(12));
        assert!("0".parse::<BookmarkId>().is_err());
        assert!("abc".parse::<BookmarkId>().is_err());
    }

    #[test]
    fn displays_id_title_and_address() {
        let b = Bookmark {
            id: BookmarkId(7),
            url: Url::parse("https://docs.rs").unwrap(),
            title: Title::new("Docs").unwrap(),
        };
        assert_eq!(b.to_string(), "#7   Docs  <https://docs.rs>");
    }
}
