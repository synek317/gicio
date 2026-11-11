use crate::bookmark::BookmarkId;
use crate::tag::Tag;
use crate::title::Title;
use crate::url::Url;

pub const USAGE: &str = "\
usage:
  shelf add URL [TITLE] [--tag NAME]...   save a bookmark (the title defaults to the host)
  shelf list                              show all bookmarks
  shelf remove ID                         delete a bookmark
  shelf search QUERY                      find bookmarks by title, address or tag
  shelf tags                              show all tags with the number of bookmarks
  shelf stats                             show a summary of the collection";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Add { url: Url, title: Title, tags: Vec<Tag> },
    List,
    Remove { id: BookmarkId },
    Search { query: String },
    Tags,
    Stats,
    Help,
}

impl Command {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let args: Vec<String> = args.into_iter().collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match args.as_slice() {
            [] | ["help" | "-h" | "--help"] => Ok(Self::Help),
            ["add", url, rest @ ..] => {
                let url = Url::parse(url)?;
                let (words, tags) = split_tags(rest)?;
                let title = if words.is_empty() {
                    url.host().to_string()
                } else {
                    words.join(" ")
                };
                Ok(Self::Add {
                    title: Title::new(&title)?,
                    url,
                    tags,
                })
            }
            ["list"] => Ok(Self::List),
            ["remove", id] => Ok(Self::Remove { id: id.parse()? }),
            ["search", query @ ..] if !query.is_empty() => Ok(Self::Search { query: query.join(" ") }),
            ["tags"] => Ok(Self::Tags),
            ["stats"] => Ok(Self::Stats),
            _ => Err(format!("unknown command: {}\n{USAGE}", args.join(" "))),
        }
    }
}

/// Separates `--tag NAME` pairs from the words of the title.
fn split_tags<'a>(args: &[&'a str]) -> Result<(Vec<&'a str>, Vec<Tag>), String> {
    let mut words = Vec::new();
    let mut tags = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if *arg == "--tag" {
            let name = args.next().ok_or("--tag needs a name")?;
            tags.push(Tag::new(name)?);
        } else {
            words.push(*arg);
        }
    }
    Ok((words, tags))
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
    fn add_with_tags() {
        let Command::Add { title, tags, .. } =
            parse(&["add", "https://tokio.rs", "Tokio", "--tag", "Rust", "--tag", "async"]).unwrap()
        else {
            panic!()
        };
        assert_eq!(title.to_string(), "Tokio");
        assert_eq!(tags, vec![Tag::new("rust").unwrap(), Tag::new("async").unwrap()]);
        assert!(parse(&["add", "https://tokio.rs", "--tag"]).is_err());
    }

    #[test]
    fn other_commands() {
        assert_eq!(parse(&[]).unwrap(), Command::Help);
        assert_eq!(parse(&["list"]).unwrap(), Command::List);
        assert!(matches!(parse(&["remove", "#2"]).unwrap(), Command::Remove { .. }));
        assert_eq!(
            parse(&["search", "rust", "async"]).unwrap(),
            Command::Search {
                query: "rust async".into()
            }
        );
        assert!(parse(&["search"]).is_err());
        assert_eq!(parse(&["tags"]).unwrap(), Command::Tags);
        assert!(parse(&["frobnicate"]).is_err());
    }
}
