use crate::bookmark::Bookmark;
use crate::tag::Tag;
use std::collections::BTreeMap;

/// How many bookmarks carry each tag.
pub fn tag_counts(bookmarks: &[Bookmark]) -> Vec<(Tag, usize)> {
    let mut counts: BTreeMap<Tag, usize> = BTreeMap::new();
    for b in bookmarks {
        for t in &b.tags {
            *counts.entry(t.clone()).or_insert(0) += 1;
        }
    }
    counts.into_iter().collect()
}

/// The tag used most often.
pub fn top_tag(bookmarks: &[Bookmark]) -> Option<Tag> {
    tag_counts(bookmarks)
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(t, _)| t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::parse_line;

    #[test]
    fn counts_each_tag() {
        let all: Vec<Bookmark> = [
            "1\thttps://tokio.rs\tTokio\trust,async",
            "2\thttps://docs.rs\tDocs\trust",
        ]
        .into_iter()
        .map(|l| parse_line(l).unwrap())
        .collect();
        let counts = tag_counts(&all);
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(Tag::new("rust").unwrap(), 2)));
    }
}
