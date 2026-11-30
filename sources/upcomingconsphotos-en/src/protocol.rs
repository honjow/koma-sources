const ARCHIVE: &str = "https://upcomingcons.com/all-pictures";
const WORK: &str = "upcomingcons:event:";
const CHAPTER: &str = "upcomingcons:album:";
const EVENT: &str = "/upcomingcons/";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "order",
            "filter.order",
            &[("", "filter.newest"), ("oldest", "filter.oldest")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "upcomingcons.com"
}

fn site_url(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.query().is_none() && u.fragment().is_none()).then_some(u)
}

fn key(s: &str) -> Option<&str> {
    let (id, name) = s.split_once('-')?;
    positive(id)?;
    (!name.is_empty()
        && name.len() < 120
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    .then_some(s)
}

fn object(raw: &str, dir: &str) -> Option<Url> {
    let u = site_url(raw)?;
    let path = u
        .path()
        .strip_prefix("/rails/active_storage/")?
        .strip_prefix(dir)?;
    (!path.is_empty() && is_picture(&u)).then_some(u)
}

fn thumb(raw: &str) -> Option<Url> {
    object(raw, "representations/redirect/")
}
fn original(raw: &str) -> Option<Url> {
    object(raw, "blobs/redirect/")
}
fn album_url(k: &str) -> String {
    format!("{BASE}{EVENT}{k}/pictures")
}

struct Album {
    key: String,
    title: String,
    cover: String,
}
impl Album {
    fn row(&self) -> Value {
        let mut row = item(&format!("{WORK}{}", self.key), &self.title, &self.cover);
        row["url"] = json!(album_url(&self.key));
        row["authors"] = json!(["UpcomingCons"]);
        row["status"] = json!("completed");
        row
    }
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    for card in doc.all(".conpix")? {
        let Some(a) = card.one("h2 a[href]") else {
            continue;
        };
        let Some(u) = site_url(&a.attr("href")?) else {
            continue;
        };
        let Some(k) = u.path().strip_prefix(EVENT).and_then(key) else {
            continue;
        };
        let title = a.text()?;
        if title.is_empty() || !title.to_lowercase().contains(&q) || !seen.insert(k.to_string()) {
            continue;
        }
        let cover = thumb(&attr(&card, ".pic img[src]", "src"))
            .map(|u| u.to_string())
            .unwrap_or_default();
        rows.push(Album {
            key: k.into(),
            title,
            cover,
        });
    }
    if search && filter_value(v, "order", &["oldest"])? == "oldest" {
        rows.reverse();
    }
    browse_page(v, rows.into_iter().map(|a| a.row()).collect(), 4)
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(key)
        .ok_or("invalid_request")
}

fn gallery(k: &str) -> Result<Node> {
    Node::parse(&http(&album_url(k))?)
}

fn title(doc: &Node, k: &str) -> Result<String> {
    let Some(a) = doc.one("#content h1 a[href]") else {
        return Err("parse_error");
    };
    if site_url(&a.attr("href")?)
        .and_then(|url| url.path().strip_prefix(EVENT).map(String::from))
        .as_deref()
        != Some(k)
    {
        return Err("not_found");
    }
    a.text()
}

fn photo_key(u: &Url) -> Option<(&str, u64)> {
    let (k, id) = u.path().strip_prefix(EVENT)?.split_once("/photo/")?;
    Some((key(k)?, positive(id)?))
}

fn photos(doc: &Node, k: &str) -> Result<Vec<(u64, Url)>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("#content .txt-center a[href]")?
        .into_iter()
        .filter_map(|a| {
            let u = site_url(&a.attr("href").ok()?)?;
            let (event, photo) = photo_key(&u)?;
            (event == k && seen.insert(photo)).then_some((photo, u))
        })
        .collect())
}

fn details(v: &Value) -> Result<Value> {
    let k = work(v)?;
    let doc = gallery(k)?;
    let name = title(&doc, k)?;
    let cover = thumb(&attr(&doc, "#content .txt-center a[href] img[src]", "src"))
        .map(|u| u.to_string())
        .unwrap_or_default();
    let mut row = Album {
        key: k.into(),
        title: name,
        cover,
    }
    .row();
    let desc = text(&doc, "#content p");
    if !desc.is_empty() {
        row["description"] = json!(desc);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let k = work(v)?;
    let doc = gallery(k)?;
    let count = photos(&doc, k)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{k}"),
        title: title(&doc, k)?,
        url: album_url(k),
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let k = chapter
        .strip_prefix(CHAPTER)
        .and_then(key)
        .ok_or("invalid_request")?;
    Ok(photos(&gallery(k)?, k)?
        .into_iter()
        .enumerate()
        .map(|(i, (id, u))| page_value(chapter, &id.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let u = if let Some(thumb) = thumb(raw) {
        thumb
    } else {
        let photo = site_url(raw)
            .filter(|u| photo_key(u).is_some())
            .ok_or("invalid_request")?;
        let doc = Node::parse(&http(photo.as_str())?)?;
        original(&attr(&doc, "#content .txt-center img[src]", "src"))
            .ok_or("chapter_unavailable")?
    };
    // Let the site issue its current redirect. CDN URLs expire and are not page IDs.
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
