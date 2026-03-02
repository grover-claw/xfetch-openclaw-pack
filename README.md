# xfetch + OpenClaw X Content Fetch Skill

A small, distribution-ready bundle containing:

1. `tool/xfetch` — a Rust CLI that fetches X/Twitter status content via FxTwitter API.
2. `skill/x-content-fetch` — an OpenClaw skill that uses `xfetch` first and only falls back when needed.

## What this repo is for

- Quickly extract tweet/article text from `x.com` / `twitter.com` status URLs.
- Plug that behavior into OpenClaw with a reusable skill.

## Contents

- `tool/xfetch/` Rust CLI source
- `skill/x-content-fetch/` OpenClaw skill package source

## Safety notes

This repository has been scrubbed for distribution:

- No local machine paths
- No chat IDs
- No tokens/secrets/credentials
- No build artifacts (`target/`) included

## Build `xfetch`

Requirements:

- Rust toolchain (`cargo`)

Build:

```bash
cd tool/xfetch
cargo build --release
```

Run:

```bash
./target/release/xfetch 'https://x.com/<user>/status/<id>'
```

Optional install:

```bash
install -m 0755 ./target/release/xfetch ~/.local/bin/xfetch
```

## Use the OpenClaw skill

Skill files are in:

```text
skill/x-content-fetch
```

Copy that folder into your OpenClaw `skills/` directory (or package with your preferred skill workflow).

## Example

```bash
xfetch 'https://x.com/OpenAI/status/1234567890123456789'
```

Returns compact JSON with fields like:

- `text`
- `author_name`
- `likes`, `retweets`, `replies`, etc.
- `is_article`, `article_title`, `article_full_text` (when present)

## License

MIT (see `LICENSE`).
