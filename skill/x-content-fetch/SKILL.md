---
name: x-content-fetch
description: Fetch, summarize, and extract content from X/Twitter links (x.com or twitter.com), including posts and X Articles. Use whenever a user provides an X/Twitter status URL or asks for the text/content of a tweet/thread/article. Must try the local xfetch CLI first before any browser automation.
---

# X content fetch (mirror-first)

When the user provides an X/Twitter URL, **do not** start with browser automation.

## Required workflow

1) **Normalize the input URL**
- Accept `https://x.com/<user>/status/<id>` and `https://twitter.com/<user>/status/<id>` (may include query params).
- If it’s not a status URL, ask for the exact status link.

2) **Try `xfetch` first (mandatory)**
Run:

```sh
xfetch '<URL>'
```

- Output is **JSON (non-pretty)**.
- Default output is **minimal + clean**, including:
  - `text`, `author_name`, `author_followers`, `posted_at`
  - `likes`, `retweets`, `bookmarks`, `replies`, `quotes`, `views`
  - `media` (best-effort)
  - `is_article`, `article_title`, `article_full_text` (if article)

3) **Verbose mode (only when needed)**
If you need additional fields for debugging or a one-off deeper extraction:

```sh
xfetch --verbose '<URL>'
```

This returns the full raw API JSON.

4) **If `xfetch` fails**
- Report the failure reason briefly.
- Then fall back in this order:
  a) Try the alternate domain approach (see references/fallbacks.md)
  b) Use browser automation as last resort

## Output guidance

- Prefer quoting the extracted `text` (or `article_title` + `article_full_text` for articles).
- Keep it short unless the user asks for full text.
- Never claim you posted, liked, replied, or DMed.

## Notes

- `xfetch` is expected to be installed globally as `xfetch` (usually in `~/.local/bin`).
- If it isn’t available, ask the user to install/build it (from this repo’s `tool/xfetch`).
