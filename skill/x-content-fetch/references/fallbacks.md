# X/Twitter fetch fallbacks (future expansion)

Primary path is always `xfetch`.

If `xfetch` fails (API down / blocked / unexpected schema), fall back in this order:

1) **Alternate FixTweet domain**
- Docs mention: `twittpr.com` (domain swap, same path)

2) **HTML OG tag scrape (best-effort)**
- Fetch the FixTweet HTML page (domain swap) and parse `og:description` / `og:title`.
- This is less reliable for articles.

3) **Browser automation (last resort)**
- Only when needed to access content not available via FixTweet.
- Do not attempt CAPTCHA solving.

Keep these as best-effort; avoid brittle hacks.
