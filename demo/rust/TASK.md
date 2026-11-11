Add tags and search to shelf.

- `shelf add URL [TITLE] --tag NAME` (the option can be repeated) saves tags with the bookmark.
- Tag names are lowercase and contain no spaces.
- `shelf search QUERY` finds bookmarks whose title, address or tags contain QUERY, ignoring case,
  and prints at most 20 results.
- `shelf tags` lists all tags with the number of bookmarks, most used first.
- `shelf import FILE` imports bookmarks from a bookmarks HTML file exported by a web browser.
- Bookmark files written by earlier versions of shelf keep working.
