const ARCHIVE: &str = "https://www.woodenkatphoto.com/portfolio";
const COLLECTION: &str = "https://www.woodenkatphoto.com/portfolio-collections/my-portfolio/";
const WORK: &str = "woodenkatphoto:gallery:";
const CHAPTER: &str = "woodenkatphoto:album:";
const PHOTO_SELECTOR: &str =
    "[data-hook='image-item'] img[data-hook='gallery-item-image-img'][src]";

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
    host == "static.wixstatic.com"
}

fn key(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 160
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_')))
    .then_some(s)
}

fn canonical(slug: &str) -> String {
    format!("{COLLECTION}{slug}")
}

fn photo(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    let file = u
        .path()
        .strip_prefix("/media/")?
        .split('/')
        .next()?
        .replace("%7E", "~");
    if !file.starts_with("490dac_")
        || !file
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'~' | b'-' | b'.'))
    {
        return None;
    }
    // The SSR image URL identifies the source file before the Wix transform.
    // Strip the 1×1 preload and AVIF display transforms to retain the original.
    let u = Url::parse(&format!("https://static.wixstatic.com/media/{file}")).ok()?;
    is_picture(&u).then_some(u)
}

fn thumbnail(image: &Url) -> String {
    let filename = image.path().trim_start_matches("/media/");
    format!("{image}/v1/fit/w_384,h_512,q_85/{filename}")
}

fn row(slug: &str, title: &str, image: &str, description: &str) -> Value {
    let mut out = item(&format!("{WORK}{slug}"), title, image);
    out["url"] = json!(canonical(slug));
    out["authors"] = json!(["Wooden Kat Photo"]);
    out["tags"] = json!(["Cosplay", "Photography"]);
    out["status"] = json!("completed");
    out["description"] = json!(description);
    out
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let reverse = search && filter_value(v, "order", &["oldest"])? == "oldest";
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for a in doc.all("main a[data-hook='item-link-wrapper'][href]")? {
        let href = a.attr("href")?;
        let Some(slug) = href.strip_prefix(COLLECTION).and_then(key) else {
            continue;
        };
        let title = attr(&a, "[data-hook='item-action']", "aria-label");
        let summary = text(&a, "[data-hook='item-description']");
        if title.trim().is_empty()
            || (!title.to_lowercase().contains(&q) && !summary.to_lowercase().contains(&q))
            || !seen.insert(slug.to_string())
        {
            continue;
        }
        let url = attr(&a, "img[data-hook='gallery-item-image-img'][src]", "src");
        let cover = photo(&url).map(|u| thumbnail(&u)).unwrap_or_default();
        rows.push(row(slug, title.trim(), &cover, &summary));
    }
    if reverse {
        rows.reverse();
    }
    browse_page(v, rows, 4)
}

fn album(slug: &str) -> Result<Node> {
    Node::parse(&http(&canonical(slug))?)
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(key)
        .ok_or("invalid_request")
}

fn album_title(doc: &Node) -> Result<String> {
    let title = attr(doc, "meta[property='og:title']", "content");
    if title.trim().is_empty() {
        return Err("not_found");
    }
    Ok(title.trim().into())
}

fn details(v: &Value) -> Result<Value> {
    let slug = work(v)?;
    let doc = album(slug)?;
    let url = attr(&doc, "meta[property='og:image']", "content");
    let cover = photo(&url)
        .or_else(|| photo(&attr(&doc, PHOTO_SELECTOR, "src")))
        .map(|u| thumbnail(&u))
        .unwrap_or_default();
    let summary = attr(&doc, "meta[property='og:description']", "content");
    Ok(row(slug, &album_title(&doc)?, &cover, summary.trim()))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(PHOTO_SELECTOR)?
        .into_iter()
        .filter_map(|a| photo(&a.attr("src").ok()?))
        .filter(|u| seen.insert(u.to_string()))
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let slug = work(v)?;
    let doc = album(slug)?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{slug}"),
        title: album_title(&doc)?,
        url: canonical(slug),
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let slug = chapter
        .strip_prefix(CHAPTER)
        .and_then(key)
        .ok_or("invalid_request")?;
    Ok(photos(&album(slug)?)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let image = photo(raw).ok_or("invalid_request")?;
    if image.as_str() != raw && thumbnail(&image) != raw {
        return Err("invalid_request");
    }
    Ok(json!({"url":raw,"headers":image_headers()}))
}
