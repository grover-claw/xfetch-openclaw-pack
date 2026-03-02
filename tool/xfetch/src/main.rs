use anyhow::{anyhow, Context, Result};
use clap::Parser;
use html_escape::decode_html_entities;
use serde::Serialize;
use serde_json::Value;
use std::io::{self, Read};
use url::Url;

#[derive(Parser, Debug)]
#[command(name = "xfetch", version, about = "Fetch X/Twitter posts & articles via FixTweet/FxTwitter API")]
struct Args {
    /// X/Twitter status URL. If omitted, read URLs from stdin (one per line).
    url: Option<String>,

    /// Return the full API JSON (verbatim) instead of the minimal cleaned output
    #[arg(long)]
    verbose: bool,

    /// Request timeout seconds
    #[arg(long, default_value_t = 30)]
    timeout: u64,
}

#[derive(Serialize)]
struct MinimalOut {
    url: String,
    author_name: Option<String>,
    author_followers: Option<u64>,
    posted_at: Option<String>,

    text: Option<String>,

    likes: Option<u64>,
    retweets: Option<u64>,
    bookmarks: Option<u64>,
    replies: Option<u64>,
    quotes: Option<u64>,
    views: Option<u64>,

    media: Option<Vec<MediaItem>>,

    is_article: bool,
    article_title: Option<String>,
    article_full_text: Option<String>,
}

#[derive(Serialize)]
struct MediaItem {
    #[serde(rename = "type")]
    media_type: Option<String>,
    url: Option<String>,
}

fn parse_status_url(input: &str) -> Result<(String, String)> {
    let u = Url::parse(input).context("invalid URL")?;
    let host = u.host_str().unwrap_or("").to_lowercase();
    if host != "x.com" && host != "twitter.com" && host != "www.twitter.com" && host != "www.x.com" {
        return Err(anyhow!("expected x.com or twitter.com URL"));
    }

    // paths like /{user}/status/{id}
    let segments: Vec<_> = u
        .path_segments()
        .ok_or_else(|| anyhow!("missing path segments"))?
        .collect();

    let status_pos = segments.iter().position(|s| *s == "status");
    let Some(i) = status_pos else {
        return Err(anyhow!("not a status URL (missing /status/)") );
    };
    if i == 0 || i + 1 >= segments.len() {
        return Err(anyhow!("could not parse username/tweet id"));
    }
    let username = segments[i - 1].to_string();
    let tweet_id = segments[i + 1].to_string();

    if !tweet_id.chars().all(|c| c.is_ascii_digit()) {
        return Err(anyhow!("tweet id is not numeric"));
    }

    Ok((username, tweet_id))
}

fn v_str<'a>(v: &'a Value, path: &[&str]) -> Option<String> {
    let mut cur = v;
    for p in path {
        cur = cur.get(*p)?;
    }
    cur.as_str().map(|s| s.to_string())
}

fn v_u64(v: &Value, path: &[&str]) -> Option<u64> {
    let mut cur = v;
    for p in path {
        cur = cur.get(*p)?;
    }
    if let Some(n) = cur.as_u64() {
        Some(n)
    } else if let Some(s) = cur.as_str() {
        s.parse::<u64>().ok()
    } else {
        None
    }
}

fn extract_media(tweet: &Value) -> Option<Vec<MediaItem>> {
    // Try a few common locations used by FixTweet variants.
    // We keep it intentionally minimal: type + best-effort URL.

    let mut out: Vec<MediaItem> = Vec::new();

    // media_entities[] with media_info.original_img_url
    if let Some(arr) = tweet.get("media_entities").and_then(|v| v.as_array()) {
        for e in arr {
            let media_type = e.get("type").and_then(|v| v.as_str()).map(|s| s.to_string());
            let url = e
                .get("media_info")
                .and_then(|mi| mi.get("original_img_url").or_else(|| mi.get("url")))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if media_type.is_some() || url.is_some() {
                out.push(MediaItem { media_type, url });
            }
        }
    }

    // media[] with url
    if let Some(arr) = tweet.get("media").and_then(|v| v.as_array()) {
        for e in arr {
            let media_type = e.get("type").and_then(|v| v.as_str()).map(|s| s.to_string());
            let url = e
                .get("url")
                .or_else(|| e.get("preview"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if media_type.is_some() || url.is_some() {
                out.push(MediaItem { media_type, url });
            }
        }
    }

    if out.is_empty() { None } else { Some(out) }
}

async fn fetch_one(url: &str, verbose: bool, timeout_s: u64) -> Result<String> {
    let (username, tweet_id) = parse_status_url(url)?;
    let api_url = format!("https://api.fxtwitter.com/{}/status/{}", username, tweet_id);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_s))
        .user_agent("xfetch/0.1 (+https://docs.fxtwitter.com/)")
        .build()
        .context("failed to build HTTP client")?;

    let resp = client
        .get(&api_url)
        .send()
        .await
        .with_context(|| format!("request failed: {}", api_url))?;

    let status = resp.status();
    let body: Value = resp
        .json()
        .await
        .context("failed to parse JSON response")?;

    if !status.is_success() {
        return Err(anyhow!("HTTP {} from api.fxtwitter.com", status));
    }

    if verbose {
        return Ok(serde_json::to_string(&body)?);
    }

    let code = body.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
    if code != 200 {
        let msg = body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown");
        return Err(anyhow!("FxTwitter returned code {}: {}", code, msg));
    }

    let tweet = body
        .get("tweet")
        .ok_or_else(|| anyhow!("missing tweet field"))?;

    let text_raw = tweet.get("text").and_then(|v| v.as_str()).map(|s| s.to_string());
    let text = text_raw.map(|t| decode_html_entities(&t).to_string());

    let author_name = v_str(tweet, &["author", "name"]);
    let author_followers = v_u64(tweet, &["author", "followers"])
        .or_else(|| v_u64(tweet, &["author", "followers_count"]));

    let likes = v_u64(tweet, &["likes"]);
    let retweets = v_u64(tweet, &["retweets"]);
    let bookmarks = v_u64(tweet, &["bookmarks"]);
    let replies = v_u64(tweet, &["replies"]).or_else(|| v_u64(tweet, &["replies_count"]));
    let quotes = v_u64(tweet, &["quotes"]).or_else(|| v_u64(tweet, &["quote_count"]));
    let views = v_u64(tweet, &["views"]);
    let posted_at = v_str(tweet, &["created_at"]);

    let media = extract_media(tweet);

    // Article support
    let article = tweet.get("article");
    let (is_article, article_title, article_full_text) = if let Some(a) = article {
        let title = a
            .get("title")
            .and_then(|v| v.as_str())
            .map(|s| decode_html_entities(s).to_string());

        let blocks = a
            .get("content")
            .and_then(|c| c.get("blocks"))
            .and_then(|b| b.as_array());

        let full_text = blocks.map(|arr| {
            let mut parts: Vec<String> = Vec::new();
            for b in arr {
                if let Some(t) = b.get("text").and_then(|v| v.as_str()) {
                    let s = decode_html_entities(t).to_string();
                    if !s.trim().is_empty() {
                        parts.push(s);
                    }
                }
            }
            parts.join("\n\n")
        });

        (true, title, full_text)
    } else {
        (false, None, None)
    };

    let out = MinimalOut {
        url: url.to_string(),
        author_name,
        author_followers,
        posted_at,
        text,
        likes,
        retweets,
        bookmarks,
        replies,
        quotes,
        views,
        media,
        is_article,
        article_title,
        article_full_text,
    };

    Ok(serde_json::to_string(&out)?)
}

#[tokio::main]
async fn main() {
    if let Err(e) = real_main().await {
        eprintln!("xfetch error: {:#}", e);
        std::process::exit(1);
    }
}

async fn real_main() -> Result<()> {
    let args = Args::parse();

    if let Some(url) = args.url.as_deref() {
        let s = fetch_one(url, args.verbose, args.timeout).await?;
        println!("{}", s);
        return Ok(());
    }

    // Read URLs from stdin
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).ok();
    let urls: Vec<String> = buf
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect();

    if urls.is_empty() {
        return Err(anyhow!("no URL provided and stdin was empty"));
    }

    for (idx, u) in urls.iter().enumerate() {
        let s = fetch_one(u, args.verbose, args.timeout)
            .await
            .with_context(|| format!("failed for input line {}", idx + 1))?;
        println!("{}", s);
    }

    Ok(())
}
