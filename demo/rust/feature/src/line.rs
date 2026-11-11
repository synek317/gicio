//! One bookmark per line of the bookmarks file: `ID<TAB>URL<TAB>TITLE<TAB>TAGS`, tags separated by commas.
//! Files written before tags existed have no fourth column.

use crate::bookmark::Bookmark;
use crate::tag::Tag;
use crate::title::Title;
use crate::url::Url;

pub fn parse_line(line: &str) -> Result<Bookmark, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    let id = fields[0].parse().unwrap();
    let url = Url::parse(fields[1])?;
    let title = Title::new(fields[2])?;
    let tags = match fields.get(3) {
        Some(t) if !t.is_empty() => t.split(',').map(Tag::new).collect::<Result<Vec<_>, _>>()?,
        _ => Vec::new(),
    };
    Ok(Bookmark { id, url, title, tags })
}

pub fn format_line(b: &Bookmark) -> String {
    let tags: Vec<&str> = b.tags.iter().map(Tag::as_str).collect();
    format!("{}\t{}\t{}\t{}", b.id, b.url, b.title, tags.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let line = "4\thttps://docs.rs\tDocs\trust,docs";
        assert_eq!(format_line(&parse_line(line).unwrap()), line);
    }

    #[test]
    fn reads_lines_without_tags() {
        let b = parse_line("4\thttps://docs.rs\tDocs").unwrap();
        assert!(b.tags.is_empty());
    }
}
