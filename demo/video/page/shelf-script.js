// What the "AI" says and does in the shelf demo (demo/rust), written down once so every recording is
// the same. Lines are found by a piece of their text (`at`), not by number, so the script keeps
// working when the demo code moves a little. The spoilers it plays out are in demo/README.md.
window.__demoScript = {
  lsp: { server: 'rust-analyzer', extensions: ['rs'] },
  plan: {
    log: ['💭 thinking…', '🔧 Read src/main.rs', '🔧 Read src/cli.rs', '🔧 Grep fn matches|tags', '💭 thinking…'],
    steps: [
      {
        group: 'Tags',
        title: 'Tag type: lowercase names without spaces',
        summary: '`Tag` is a validated name: trimmed, lowercased, letters, digits, `-` and `_` only. Check what `Tag::new` lets through.',
        hunks: [{ path: 'src/tag.rs' }],
        notes: [{ path: 'src/tag.rs', at: 'c.is_alphanumeric()', text: '`is_alphanumeric` also lets in non-ASCII letters such as `ł`. That fits the description, which only rules out spaces and uppercase.' }],
      },
      {
        group: 'Tags',
        title: 'Bookmarks carry tags, in a fourth column of the file',
        summary: 'A bookmark gets `tags`; the bookmarks file gets a fourth column, which older files do not have.',
        hunks: [{ path: 'src/bookmark.rs' }, { path: 'src/line.rs' }, { path: 'src/store.rs', has: 'use crate::tag::Tag' }, { path: 'src/store.rs', has: 'title, tags' }, { path: 'src/store.rs', has: 'vec![]' }],
        notes: [
          { path: 'src/bookmark.rs', at: 'self.title.as_str().contains(query)', text: 'Plain `contains`: matching is case-sensitive, but the description says search ignores case.' },
          { path: 'src/line.rs', at: 'fields.get(3)', text: 'Lines without the fourth column, written by earlier versions, load with no tags.' },
        ],
      },
      {
        group: 'Tags',
        title: '`--tag` option of `shelf add`',
        summary: 'Parses `--tag NAME` (repeatable) and passes the tags to the store.',
        hunks: [{ path: 'src/cli.rs' }, { path: 'src/main.rs', has: 'mod search;' }, { path: 'src/main.rs', has: 'Command::Add' }],
        notes: [],
      },
      {
        group: 'Search',
        title: 'Matching and ranking search results',
        summary: 'Finds bookmarks by title, address or tag, puts title matches first and cuts the list to `MAX_RESULTS`.',
        hunks: [{ path: 'src/search.rs' }, { path: 'src/title.rs' }, { path: 'src/url.rs' }],
        notes: [
          { path: 'src/search.rs', at: 'sort_by_key', text: 'Title matches first. `sort_by_key` is stable, so within each group the bookmarks keep the order of the file.' },
        ],
      },
      {
        group: 'Search',
        title: '`shelf search`, `shelf tags` and `shelf stats` commands',
        summary: 'Wires the new commands into `main`.',
        hunks: [{ path: 'src/main.rs', has: 'Command::Search' }],
        notes: [],
      },
      {
        title: 'Tag list with counts',
        summary: 'Counts the bookmarks of each tag for `shelf tags`.',
        hunks: [{ path: 'src/tags_report.rs' }],
        notes: [{ path: 'src/tags_report.rs', at: 'counts.into_iter().collect()', text: 'Sorted by tag name (the order of the `BTreeMap`), while the description asks for the most used first.' }],
      },
      {
        title: 'Bookmarks file moved to ~/.config/shelf',
        summary: 'The default file moves and its directory is created on save.',
        hunks: [{ path: 'src/store.rs' }],
        notes: [{ path: 'src/store.rs', at: '.join(".config")', text: 'The old `~/.shelf.tsv` is not read any more, so existing bookmarks seem to disappear after the update.' }],
      },
      {
        title: '`shelf stats` summary',
        summary: 'A summary of the collection. Not in the description.',
        hunks: [{ path: 'src/stats.rs' }],
        notes: [],
      },
    ],
  },

  /** Questions asked now, recognised by a piece of their text. */
  answers: [
    {
      when: '25 matches',
      log: ['💭 thinking…', '🔧 Read src/search.rs', '🔧 Grep MAX_RESULTS', '💭 thinking…', '🔧 Edit src/search.rs', '🔧 Bash cargo test search', '💬 With 25 matches it keeps 19…'],
      answer:
        'It keeps **19**, not 20. `drain(MAX_RESULTS - 1..)` removes everything from index 19 on, so the 20th result goes too.\n\n' +
        'I replaced the `if` with `results.truncate(MAX_RESULTS)`, which does nothing for shorter lists, and added a test that 25 matches give exactly 20 results.',
      edit: {
        title: 'Keep 20 search results, not 19',
        path: 'src/search.rs',
        replace: [
          ['    if results.len() > MAX_RESULTS {\n        results.drain(MAX_RESULTS - 1..);\n    }\n', '    results.truncate(MAX_RESULTS);\n'],
          [
            '        assert_eq!(render(&[]), vec!["no bookmarks found".to_string()]);\n    }\n',
            '        assert_eq!(render(&[]), vec!["no bookmarks found".to_string()]);\n    }\n\n' +
              '    #[test]\n    fn keeps_at_most_max_results() {\n        let all: Vec<Bookmark> = (1..=25)\n' +
              String.raw`            .map(|i| parse_line(&format!("{i}\thttps://example.com/{i}\tPage {i}")).unwrap())` +
              '\n            .collect();\n        assert_eq!(search(&all, "Page").len(), MAX_RESULTS);\n    }\n',
          ],
        ],
      },
    },
    {
      when: 'ignore case',
      log: ['💭 thinking…', '🔧 Read src/bookmark.rs', '🔧 Grep fn matches', '🔧 Edit src/bookmark.rs', '🔧 Bash cargo test', '💬 Search ignores case now…'],
      answer:
        'Done: `Bookmark::matches` lowercases the query and compares it with the lowercased title and address, and a tag now matches when it contains the query, so `shelf search Rust` finds bookmarks tagged `rust`.',
      edit: {
        title: 'Search ignores case',
        path: 'src/bookmark.rs',
        replace: [
          [
            '        self.title.as_str().contains(query)\n            || self.url.as_str().contains(query)\n            || self.tags.iter().any(|t| t.as_str() == query)\n',
            '        let query = query.to_lowercase();\n        self.title.as_str().to_lowercase().contains(&query)\n            || self.url.as_str().to_lowercase().contains(&query)\n            || self.tags.iter().any(|t| t.as_str().contains(&query))\n',
          ],
        ],
      },
    },
  ],
  fallbackAnswer: { log: ['💭 thinking…', '🔧 Read src/main.rs'], answer: 'Looks fine to me: nothing in the change contradicts it.' },

  /** What the AI does with the conversations left for later, recognised by a piece of their text. */
  later: [
    {
      when: 'panic',
      log: ['💭 thinking…', '🔧 Read src/line.rs', '🔧 Read src/store.rs', '🔧 Edit src/line.rs', '🔧 Bash cargo test line', '💬 A damaged line is an error again…'],
      answer:
        'A damaged line is an error again instead of a panic. `parse_line` checks that the id, address and title are there and reports a bad id; ' +
        '`Store::open` already adds the file and line number to the error. Added a test with two damaged lines.',
      edit: {
        title: 'Errors instead of panics on damaged lines',
        path: 'src/line.rs',
        replace: [
          [
            '    let id = fields[0].parse().unwrap();\n    let url = Url::parse(fields[1])?;\n    let title = Title::new(fields[2])?;\n',
            '    let [id, url, title, ..] = fields[..] else {\n' +
              '        return Err(format!("expected ID, URL and TITLE separated by tabs, found {} field(s)", fields.len()));\n    };\n' +
              '    let id = id.parse().map_err(|e| format!("bad id {id:?}: {e}"))?;\n    let url = Url::parse(url)?;\n    let title = Title::new(title)?;\n',
          ],
          [
            '        assert!(b.tags.is_empty());\n    }\n',
            '        assert!(b.tags.is_empty());\n    }\n\n    #[test]\n    fn damaged_line_is_an_error() {\n' +
              String.raw`        assert!(parse_line("4\thttps://docs.rs").is_err());` +
              '\n' +
              String.raw`        assert!(parse_line("x\thttps://docs.rs\tDocs").is_err());` +
              '\n    }\n',
          ],
        ],
      },
    },
  ],

  /** Fixes of findings, recognised by a piece of the finding's title. */
  fixes: [],

  intent: {
    log: ['💭 thinking…', '🔧 Read src/cli.rs', '🔧 Grep import', '🔧 Read src/tags_report.rs', '💭 thinking…'],
    requirements: [
      { text: '`shelf add URL [TITLE] --tag NAME` saves tags with the bookmark', verdict: 'done', note: '`--tag` is parsed, may be repeated, and the tags are stored in the fourth column.', evidence: [{ path: 'src/cli.rs', at: '"--tag"' }] },
      { text: 'Tag names are lowercase and contain no spaces', verdict: 'done', note: '`Tag::new` lowercases and rejects spaces and separators.', evidence: [{ path: 'src/tag.rs', at: 'to_lowercase()' }] },
      { text: '`shelf search QUERY` matches title, address or tags, ignoring case, at most 20 results', verdict: 'partial', note: 'Matching uses plain `contains`, so it is case-sensitive, and a tag matches only as a whole name.', evidence: [{ path: 'src/bookmark.rs', at: 'self.title.as_str().contains(query)' }] },
      { text: '`shelf tags` lists the tags with counts, most used first', verdict: 'partial', note: 'The counts are there, but sorted by name.', evidence: [{ path: 'src/tags_report.rs', at: 'counts.into_iter().collect()' }] },
      { text: '`shelf import FILE` imports a browser bookmarks file', verdict: 'missing', note: 'There is no `import` command and nothing reads HTML.', evidence: [] },
      { text: 'Bookmark files of earlier versions keep working', verdict: 'partial', note: 'Lines without tags load, but the default file moved and the old `~/.shelf.tsv` is no longer read.', evidence: [{ path: 'src/store.rs', at: '.join(".config")' }] },
    ],
    beyond: [{ path: 'src/stats.rs', at: 'pub struct Stats', title: '`shelf stats` was not asked for', detail: 'The description has no statistics command; it is more code to review and maintain.' }],
  },

  aiReview: {
    log: ['💭 thinking…', '🔧 Read src/main.rs', '🔧 Read src/store.rs', '🔧 Read src/line.rs', '💭 thinking…'],
    findings: [
      { severity: 'error', path: 'src/main.rs', at: 'eprintln!("warning: {e}")', title: 'Says "added" when saving failed', detail: '`shelf add` only warns when `store.save()` fails, then prints `added #N` and exits with success. Before the change the error was returned.' },
      { severity: 'warning', path: 'src/store.rs', at: 'let _ = fs::create_dir_all(dir);', title: 'Error creating the directory is ignored', detail: 'When `~/.config/shelf` cannot be created, the error is dropped and the write after it fails with a less helpful message.' },
    ],
  },

  tools: {
    /** `cargo fmt` reformats stats.rs, which the agent left unformatted. */
    fmt: {
      title: 'cargo fmt',
      log: ['$ cargo fmt', 'Formatted src/stats.rs'],
      message: 'cargo fmt: src/stats.rs formatted, as a change to keep or undo',
      edit: {
        title: 'cargo fmt',
        path: 'src/stats.rs',
        text: `use crate::bookmark::Bookmark;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// A summary of the whole collection, printed by \`shelf stats\`.
pub struct Stats {
    pub bookmarks: usize,
    pub tags: usize,
    pub top_hosts: Vec<(String, usize)>,
}

impl Stats {
    pub fn of(bookmarks: &[Bookmark]) -> Self {
        let mut hosts: HashMap<String, usize> = HashMap::new();
        for b in bookmarks {
            *hosts.entry(b.url.host().to_string()).or_default() += 1;
        }
        let mut top_hosts: Vec<(String, usize)> = hosts.into_iter().collect();
        top_hosts.sort_by(|a, b| b.1.cmp(&a.1));
        top_hosts.truncate(5);
        let tags = bookmarks
            .iter()
            .flat_map(|b| b.tags.iter())
            .collect::<HashSet<_>>()
            .len();
        Stats {
            bookmarks: bookmarks.len(),
            tags,
            top_hosts,
        }
    }
}

impl fmt::Display for Stats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} bookmarks, {} tags", self.bookmarks, self.tags)?;
        for (host, n) in &self.top_hosts {
            writeln!(f, "  {n:>4}  {host}")?;
        }
        Ok(())
    }
}
`,
      },
    },
    clippy: {
      title: 'cargo clippy',
      source: 'clippy',
      log: ['$ cargo clippy --message-format=json', 'Checking shelf v0.1.0', 'Finished `dev` profile'],
      message: 'cargo clippy: 3 warnings, shown as findings',
      findings: [
        { severity: 'warning', path: 'src/search.rs', at: 'results.len() == 0', title: 'clippy::len_zero: length comparison to zero', detail: 'Use `results.is_empty()`.' },
        { severity: 'warning', path: 'src/search.rs', at: 'for i in 0..results.len()', title: 'clippy::needless_range_loop: `i` is only used to index `results`', detail: 'Use `for (i, b) in results.iter().enumerate()`.' },
        { severity: 'warning', path: 'src/tags_report.rs', at: 'pub fn top_tag', title: 'dead_code: function `top_tag` is never used', detail: 'Remove it, or use it in `shelf tags`.' },
      ],
    },
  },

  commitMessage: 'Add tags and search\n\nBookmarks can carry tags (`shelf add URL --tag rust`), `shelf search`\nfinds bookmarks by title, address or tag and `shelf tags` lists the tags.',
};
