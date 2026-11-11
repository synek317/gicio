//! One bookmark per line of the bookmarks file: `ID<TAB>URL<TAB>TITLE`.

use crate::bookmark::Bookmark;
use crate::title::Title;
use crate::url::Url;

pub fn parse_line(line: &str) -> Result<Bookmark, String> {
    let mut fields = line.split('\t');
    let id = fields.next().ok_or("missing number")?.parse()?;
    let url = Url::parse(fields.next().ok_or("missing address")?)?;
    let title = Title::new(fields.next().ok_or("missing title")?)?;
    Ok(Bookmark { id, url, title })
}

pub fn format_line(b: &Bookmark) -> String {
    format!("{}\t{}\t{}", b.id, b.url, b.title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let line = "4\thttps://docs.rs\tDocs";
        assert_eq!(format_line(&parse_line(line).unwrap()), line);
    }

    #[test]
    fn reports_missing_fields() {
        assert_eq!(parse_line("4\thttps://docs.rs").unwrap_err(), "missing title");
        assert!(parse_line("x\thttps://docs.rs\tDocs").is_err());
    }
}
