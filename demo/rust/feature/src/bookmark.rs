use crate::tag::Tag;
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
    pub tags: Vec<Tag>,
}

impl Bookmark {
    /// Whether the title, the address or one of the tags contains `query`.
    pub fn matches(&self, query: &str) -> bool {
        self.title.as_str().contains(query)
            || self.url.as_str().contains(query)
            || self.tags.iter().any(|t| t.as_str() == query)
    }
}

impl fmt::Display for Bookmark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:<3} {}  <{}>", self.id, self.title, self.url)?;
        if !self.tags.is_empty() {
            let tags: Vec<&str> = self.tags.iter().map(Tag::as_str).collect();
            write!(f, "  [{}]", tags.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bookmark(tags: &[&str]) -> Bookmark {
        Bookmark {
            id: BookmarkId(7),
            url: Url::parse("https://docs.rs").unwrap(),
            title: Title::new("Docs").unwrap(),
            tags: tags.iter().map(|t| Tag::new(t).unwrap()).collect(),
        }
    }

    #[test]
    fn parses_ids_with_or_without_hash() {
        assert_eq!("3".parse::<BookmarkId>().unwrap(), BookmarkId(3));
        assert_eq!("#12".parse::<BookmarkId>().unwrap(), BookmarkId(12));
        assert!("0".parse::<BookmarkId>().is_err());
        assert!("abc".parse::<BookmarkId>().is_err());
    }

    #[test]
    fn displays_id_title_address_and_tags() {
        assert_eq!(bookmark(&[]).to_string(), "#7   Docs  <https://docs.rs>");
        assert_eq!(
            bookmark(&["rust", "docs"]).to_string(),
            "#7   Docs  <https://docs.rs>  [rust, docs]"
        );
    }

    #[test]
    fn matches_title_address_and_tags() {
        let b = bookmark(&["rust"]);
        assert!(b.matches("Doc"));
        assert!(b.matches("docs.rs"));
        assert!(b.matches("rust"));
        assert!(!b.matches("python"));
    }
}
