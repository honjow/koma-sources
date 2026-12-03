use alloc::{collections::BTreeSet, string::String, vec::Vec};
use serde_json::Value;
use url::Url;

pub const HOST: &str = "sofiaeotto2.blogspot.com";
pub const BATCH: usize = 50;
const ATOM_PREFIX: &str = "tag:blogger.com,1999:blog-4310832794496447095.post-";

pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 20
        && !key.starts_with('0')
        && key.bytes().all(|byte| byte.is_ascii_digit())
}

pub fn entry_key(entry: &Value) -> Option<&str> {
    entry["id"]["$t"]
        .as_str()?
        .strip_prefix(ATOM_PREFIX)
        .filter(|key| valid_key(key))
}

pub fn post_url(mut url: Url) -> Option<Url> {
    if url.host_str()? != HOST
        || !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    let mut parts = url.path().strip_prefix('/')?.split('/');
    let year = parts.next()?;
    let month = parts.next()?;
    let slug = parts.next()?.strip_suffix(".html")?;
    if year.len() != 4
        || !year.bytes().all(|byte| byte.is_ascii_digit())
        || month.len() != 2
        || !matches!(month.parse::<u8>(), Ok(1..=12))
        || slug.is_empty()
        || !slug
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        || parts.next().is_some()
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_query(None);
    url.set_fragment(None);
    Some(url)
}

#[derive(Debug)]
pub struct Post {
    pub key: String,
    pub url: Url,
    pub title: String,
    pub published: Option<String>,
    pub position: usize,
}

#[derive(Debug)]
pub struct Feed {
    pub posts: Vec<Post>,
    pub next: Option<usize>,
}

pub fn parse(feed_json: &str, start: usize) -> Option<Feed> {
    let offset = start.checked_sub(1)?;
    let document: Value = serde_json::from_str(feed_json).ok()?;
    let feed = &document["feed"];
    let number = |key| feed[key]["$t"].as_str()?.parse::<usize>().ok();
    let total = number("openSearch$totalResults")?;
    let empty = Vec::new();
    let entries = match feed.get("entry") {
        None if start > total => &empty,
        Some(entries) => entries.as_array()?,
        _ => return None,
    };
    if entries.len() != total.saturating_sub(offset).min(BATCH)
        || (!entries.is_empty() && number("openSearch$startIndex")? != start)
    {
        return None;
    }
    let next = start
        .checked_add(entries.len())
        .filter(|next| *next <= total);
    let mut posts = Vec::with_capacity(entries.len());
    let mut keys = BTreeSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let key = entry_key(entry)?;
        let href = entry["link"]
            .as_array()?
            .iter()
            .find(|link| link["rel"].as_str() == Some("alternate"))?["href"]
            .as_str()?;
        let url = post_url(Url::parse(href).ok()?)?;
        let title = entry["title"]["$t"].as_str()?.trim();
        if title.is_empty() {
            return None;
        }
        if keys.insert(key) {
            posts.push(Post {
                key: String::from(key),
                url,
                title: String::from(title),
                published: entry["published"]["$t"].as_str().map(String::from),
                // Blogger lists newest first. The oldest item stays at position 0
                // when the author publishes a new post at the head of the feed.
                position: total - start - index,
            });
        }
    }
    Some(Feed { posts, next })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn feed_cursor_and_positions_ignore_display_number_collisions() {
        let post = |i| {
            json!({
                "title": {"$t": "Mesmo título # 78"},
                "id": {"$t": alloc::format!("{ATOM_PREFIX}{i}")},
                "published": {"$t": "2018-06-01"},
                "link": [{"rel": "alternate", "href": alloc::format!("https://{HOST}/2018/06/post-{i}.html")}],
            })
        };
        let response = |start, entries| {
            json!({"feed": {
                "openSearch$totalResults": {"$t": "51"},
                "openSearch$startIndex": {"$t": start},
                "entry": entries,
            }})
            .to_string()
        };
        let first = parse(&response("1", (1..=50).map(post).collect::<Vec<_>>()), 1).unwrap();
        let last = parse(&response("51", vec![post(51)]), 51).unwrap();
        assert_eq!(
            (first.posts.len(), first.next, first.posts[49].position),
            (50, Some(51), 1)
        );
        assert_eq!((last.posts[0].position, last.next), (0, None));
        assert_eq!(last.posts[0].title, first.posts[0].title);
        assert_ne!(last.posts[0].key, first.posts[0].key);
        assert_eq!(last.posts[0].published.as_deref(), Some("2018-06-01"));
        assert!(parse(&response("51", vec![post(51)]), 1).is_none());
    }
}
