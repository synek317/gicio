use crate::bookmark::BookmarkId;
use crate::title::Title;
use crate::url::Url;

pub const USAGE: &str = "\
usage:
  shelf add URL [TITLE]   save a bookmark (the title defaults to the host)
  shelf list              show all bookmarks
  shelf remove ID         delete a bookmark";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Add { url: Url, title: Title },
    List,
    Remove { id: BookmarkId },
    Help,
}

impl Command {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let args: Vec<String> = args.into_iter().collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match args.as_slice() {
            [] | ["help" | "-h" | "--help"] => Ok(Self::Help),
            ["add", url, title @ ..] => {
                let url = Url::parse(url)?;
                let title = if title.is_empty() {
                    url.host().to_string()
                } else {
                    title.join(" ")
                };
                Ok(Self::Add {
                    title: Title::new(&title)?,
                    url,
                })
            }
            ["list"] => Ok(Self::List),
            ["remove", id] => Ok(Self::Remove { id: id.parse()? }),
            _ => Err(format!("unknown command: {}\n{USAGE}", args.join(" "))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        Command::parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn add_with_and_without_title() {
        let Command::Add { title, .. } = parse(&["add", "https://docs.rs/tokio"]).unwrap() else {
            panic!()
        };
        assert_eq!(title.to_string(), "docs.rs");
        let Command::Add { title, .. } = parse(&["add", "https://docs.rs", "Rust", "docs"]).unwrap() else {
            panic!()
        };
        assert_eq!(title.to_string(), "Rust docs");
    }

    #[test]
    fn other_commands() {
        assert_eq!(parse(&[]).unwrap(), Command::Help);
        assert_eq!(parse(&["list"]).unwrap(), Command::List);
        assert!(matches!(parse(&["remove", "#2"]).unwrap(), Command::Remove { .. }));
        assert!(parse(&["frobnicate"]).is_err());
    }
}
