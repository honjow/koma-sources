const WORK: &str = "g33k:work:";
const CHAPTER: &str = "g33k:gallery:";
const ARCHIVE: &str = "https://g33khq.org/category/photography";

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
    host == "g33khq.org"
}

fn picture(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    if u.scheme() != "https" || u.port().is_some() || u.username() != "" || u.password().is_some() {
        return None;
    }
    let path = match u.host_str()? {
        "g33khq.org" => u.path(),
        "i0.wp.com" | "i1.wp.com" | "i2.wp.com" => u.path().strip_prefix("/g33khq.org")?,
        _ => return None,
    };
    if !path.starts_with("/wp-content/uploads/") {
        return None;
    }
    let original = image_url(&format!("{BASE}{path}")).ok()?;
    is_picture(&original).then_some(original)
}

fn slug(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() < 160
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(s)
}

fn gallery_title(title: &str) -> bool {
    let title = title.to_ascii_lowercase();
    (title.contains("cosplay") || title.contains("fanime")) && title.contains("gallery")
}

fn path(s: &str) -> String {
    format!("{BASE}/{s}")
}

fn row(s: &str, title: &str, cover: &str) -> Value {
    let mut out = item(&format!("{WORK}{s}"), title, cover);
    out["url"] = json!(path(s));
    out["status"] = json!("completed");
    out["authors"] = json!(["G33K-HQ"]);
    out
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let mut found = BTreeSet::new();
    let mut entries = Vec::new();
    for card in doc.all(".td-module-container")? {
        let Some(a) = card.one(".entry-title a[href]") else {
            continue;
        };
        let title = a.text()?;
        if !gallery_title(&title) || !title.to_lowercase().contains(&q) {
            continue;
        }
        let href = a.attr("href")?;
        let Ok(u) = image_url(&href) else { continue };
        let Some(s) = slug(u.path().trim_matches('/')) else {
            continue;
        };
        if !found.insert(s.to_string()) {
            continue;
        }
        let cover = picture(&attr(&card, "[data-img-url]", "data-img-url"))
            .map(|u| u.to_string())
            .unwrap_or_default();
        entries.push(row(s, &title, &cover));
    }
    if search && filter_value(v, "order", &["oldest"])? == "oldest" {
        entries.reverse();
    }
    browse_page(v, entries, 2)
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(slug)
        .ok_or("invalid_request")
}

fn doc(s: &str) -> Result<(Node, String)> {
    let doc = Node::parse(&http(&path(s))?)?;
    let title = attr(&doc, "meta[property='og:title']", "content");
    let title = title.strip_suffix(" - G33K-HQ").unwrap_or(&title);
    if !gallery_title(title) {
        return Err("not_found");
    }
    Ok((doc, title.into()))
}

fn details(v: &Value) -> Result<Value> {
    let s = work(v)?;
    let (doc, title) = doc(s)?;
    let cover = picture(&attr(&doc, "meta[property='og:image']", "content"))
        .map(|u| u.to_string())
        .unwrap_or_default();
    let mut out = row(s, &title, &cover);
    let intro = attr(&doc, "meta[property='og:description']", "content");
    if !intro.is_empty() {
        out["description"] = json!(intro);
    }
    Ok(out)
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc.all(".td-post-content .wp-block-gallery img, .td-post-content .wp-block-jetpack-slideshow img")?.into_iter().filter_map(|i| {
        let url=picture(&i.attr("data-src").unwrap_or_default()).or_else(||picture(&i.attr("src").ok()?))?;
        seen.insert(url.to_string()).then_some(url)
    }).collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let s = work(v)?;
    let (doc, title) = doc(s)?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{s}"),
        title,
        url: path(s),
        order: 0,
        count: Some(count),
    }])
}

fn reader(ck: &str) -> Result<Vec<Value>> {
    let s = ck
        .strip_prefix(CHAPTER)
        .and_then(slug)
        .ok_or("invalid_request")?;
    Ok(photos(&doc(s)?.0)?
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(ck, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
