use crate::bookmark::Bookmark;

/// The most results `shelf search` prints.
pub const MAX_RESULTS: usize = 20;

/// Bookmarks matching `query`, best first: matches in the title come before matches in the address or tags.
pub fn search<'a>(bookmarks: &'a [Bookmark], query: &str) -> Vec<&'a Bookmark> {
    let mut results: Vec<&Bookmark> = bookmarks.iter().filter(|b| b.matches(query)).collect();
    results.sort_by_key(|b| !b.title.as_str().contains(query));
    if results.len() > MAX_RESULTS {
        results.drain(MAX_RESULTS - 1..);
    }
    results
}

/// The lines `shelf search` prints.
pub fn render(results: &[&Bookmark]) -> Vec<String> {
    let mut lines = Vec::new();
    if results.len() == 0 {
        lines.push("no bookmarks found".to_string());
    }
    for i in 0..results.len() {
        lines.push(format!("{:>2}. {}", i + 1, results[i]));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::parse_line;

    fn bookmarks() -> Vec<Bookmark> {
        [
            "1\thttps://tokio.rs\tTokio\trust,async",
            "2\thttps://docs.rs/serde\tSerde docs\trust",
            "3\thttps://docs.python.org\tPython\tpython",
        ]
        .into_iter()
        .map(|l| parse_line(l).unwrap())
        .collect()
    }

    #[test]
    fn finds_by_title_address_and_tag() {
        let all = bookmarks();
        assert_eq!(search(&all, "Tokio").len(), 1);
        assert_eq!(search(&all, "docs.").len(), 2);
        assert_eq!(search(&all, "rust").len(), 2);
    }

    #[test]
    fn title_matches_come_first() {
        let all = bookmarks();
        let found = search(&all, "docs");
        assert_eq!(found[0].title.as_str(), "Serde docs");
    }

    #[test]
    fn says_when_nothing_is_found() {
        assert_eq!(render(&[]), vec!["no bookmarks found".to_string()]);
    }
}
