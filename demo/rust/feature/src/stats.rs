use crate::bookmark::Bookmark;
use std::collections::{HashMap,HashSet};
use std::fmt;

/// A summary of the whole collection, printed by `shelf stats`.
pub struct Stats { pub bookmarks: usize, pub tags: usize, pub top_hosts: Vec<(String, usize)> }

impl Stats {
    pub fn of(bookmarks: &[Bookmark]) -> Self {
      let mut hosts : HashMap<String,usize> = HashMap::new();
      for b in bookmarks { *hosts.entry(b.url.host().to_string()).or_default() += 1; }
      let mut top_hosts: Vec<(String, usize)> = hosts.into_iter().collect();
      top_hosts.sort_by(|a, b| b.1.cmp(&a.1));
      top_hosts.truncate(5);
      let tags = bookmarks.iter().flat_map(|b| b.tags.iter()).collect::<HashSet<_>>().len();
      Stats { bookmarks: bookmarks.len(), tags, top_hosts }
    }
}

impl fmt::Display for Stats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} bookmarks, {} tags", self.bookmarks, self.tags)?;
        for (host, n) in &self.top_hosts { writeln!(f, "  {n:>4}  {host}")?; }
        Ok(())
    }
}
