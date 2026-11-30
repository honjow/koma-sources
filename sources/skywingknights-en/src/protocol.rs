const ARCHIVE: &str = "https://www.skywingknights.com/galleries/photography-gallery/";
const WORK: &str = "skywingknights:gallery:";
const CHAPTER: &str = "skywingknights:album:";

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
    host == "www.skywingknights.com"
}

fn key(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 200
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_')))
    .then_some(s)
}

fn canonical(slug: &str) -> String {
    format!("{BASE}/dt_gallery/{slug}/")
}

fn photo(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    (u.path().starts_with("/wp-content/uploads/")
        && u.query().is_none()
        && u.fragment().is_none()
        && is_picture(&u))
    .then_some(u)
}

fn row(slug: &str, title: &str, image: &str, description: &str) -> Value {
    let mut out = item(&format!("{WORK}{slug}"), title, image);
    out["url"] = json!(canonical(slug));
    out["authors"] = json!(["Skywing Knights"]);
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
    for card in doc.all("article.dt_gallery.dt_gallery_category-cosplay-photography")? {
        let title = text(&card, ".entry-title a");
        let summary = text(&card, ".entry-excerpt p");
        let href = attr(&card, ".entry-title a[href]", "href");
        let Some(slug) = href
            .strip_prefix(&format!("{BASE}/dt_gallery/"))
            .and_then(|path| path.strip_suffix('/'))
            .and_then(key)
        else {
            continue;
        };
        if title.is_empty()
            || (!title.to_lowercase().contains(&q) && !summary.to_lowercase().contains(&q))
            || !seen.insert(slug.to_string())
        {
            continue;
        }
        let url = attr(&card, ".post-thumbnail img[data-src]", "data-src");
        let cover = photo(&url).map(|u| u.to_string()).unwrap_or_default();
        rows.push(row(slug, &title, &cover, &summary));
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
    // The SEO title of the Otakon 2026 album still says 2025. Use its
    // published breadcrumb title, which also matches the portfolio card.
    let schema = text(doc, "script.yoast-schema-graph");
    if let Ok(schema) = serde_json::from_str::<Value>(&schema) {
        if let Some(title) = schema["@graph"]
            .as_array()
            .and_then(|graph| graph.iter().find(|node| node["@type"] == "BreadcrumbList"))
            .and_then(|node| node["itemListElement"].as_array())
            .and_then(|list| list.last())
            .and_then(|item| item["name"].as_str())
            .filter(|title| !title.trim().is_empty())
        {
            return Ok(title.trim().into());
        }
    }
    let title = attr(doc, "meta[property='og:title']", "content");
    let title = title.trim_end_matches(" - SkywingKnights").trim();
    if title.is_empty() {
        return Err("not_found");
    }
    Ok(title.into())
}

fn details(v: &Value) -> Result<Value> {
    let slug = work(v)?;
    let doc = album(slug)?;
    let image = attr(&doc, "meta[property='og:image']", "content");
    let cover = photo(&image).map(|u| u.to_string()).unwrap_or_default();
    let summary = attr(&doc, "meta[property='og:description']", "content");
    Ok(row(slug, &album_title(&doc)?, &cover, &summary))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".photoSlider > figure > a[href]")?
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
    let u = photo(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
