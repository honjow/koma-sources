const ARCHIVE: &str = "https://cosplay.tjc.me.uk/gallery/";
const WORK: &str = "smojcosplay:gallery:";
const CHAPTER: &str = "smojcosplay:album:";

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
    matches!(host, "cosplay.tjc.me.uk" | "www.dropbox.com")
}

fn key(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 160
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(s)
}

fn canonical(slug: &str) -> String {
    format!("{ARCHIVE}{slug}/")
}

fn thumb(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.host_str() == Some("cosplay.tjc.me.uk")
        && u.path().starts_with("/media/dropbox_thumbnail_cache/")
        && u.query().is_none()
        && u.fragment().is_none()
        && is_picture(&u))
    .then_some(u)
}

fn photo(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    if u.host_str() != Some("www.dropbox.com")
        || !u.path().starts_with("/scl/fi/")
        || u.fragment().is_some()
        || !is_picture(&u)
    {
        return None;
    }
    let mut raw_flag = false;
    let mut share_key = false;
    // Accept the public raw link already supplied by the photographer.
    for (k, v) in u.query_pairs() {
        match k.as_ref() {
            "raw" if !raw_flag && v == "1" => raw_flag = true,
            "rlkey"
                if !share_key && !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric()) =>
            {
                share_key = true;
            }
            _ => return None,
        }
    }
    (raw_flag && share_key).then_some(u)
}

fn row(slug: &str, title: &str, image: &str, date: &str) -> Value {
    let mut out = item(&format!("{WORK}{slug}"), title, image);
    out["url"] = json!(canonical(slug));
    out["authors"] = json!(["Smoj"]);
    out["tags"] = json!(["Cosplay", "Photography"]);
    out["status"] = json!("completed");
    out["description"] = json!(date);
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
    for a in doc.all("a.album[href]")? {
        let href = a.attr("href")?;
        let Some(slug) = href
            .strip_prefix("/gallery/")
            .or_else(|| href.strip_prefix(ARCHIVE))
            .and_then(|s| s.strip_suffix('/'))
            .and_then(key)
        else {
            continue;
        };
        let title = text(&a, "h2");
        let date = text(&a, ".event-date");
        if title.is_empty()
            || (!title.to_lowercase().contains(&q) && !date.to_lowercase().contains(&q))
            || !seen.insert(slug.to_string())
        {
            continue;
        }
        let url = attr(&a, ".album-thumbnail img[src]", "src");
        let cover = thumb(&url).map(|u| u.to_string()).unwrap_or_default();
        rows.push(row(slug, &title, &cover, &date));
    }
    if reverse {
        rows.reverse();
    }
    browse_page(v, rows, 8)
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
    let title = text(doc, "main h1.post-title");
    let date = text(doc, "main h1 .event-date");
    let title = title.strip_suffix(&date).unwrap_or(&title).trim();
    if title.is_empty() {
        return Err("not_found");
    }
    Ok(title.into())
}

fn details(v: &Value) -> Result<Value> {
    let slug = work(v)?;
    let doc = album(slug)?;
    let url = attr(&doc, "main section.gallery .masonry img[src]", "src");
    let cover = thumb(&url).map(|u| u.to_string()).unwrap_or_default();
    Ok(row(
        slug,
        &album_title(&doc)?,
        &cover,
        &text(&doc, "main h1 .event-date"),
    ))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("main section.gallery .masonry a.frame[href]")?
        .into_iter()
        .filter_map(|a| photo(&a.attr("href").ok()?))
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
    let u = thumb(raw).or_else(|| photo(raw)).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
