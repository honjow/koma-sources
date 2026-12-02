const LISTINGS: &[&str] = &["archive"];

fn strip_id(url: &Url) -> Option<&str> {
    let slug = url.path().strip_prefix("/strips/")?.strip_suffix('/')?;
    (!slug.is_empty()
        && slug.len() <= 240
        && !slug.contains('/')
        && url.query().is_none()
        && url.fragment().is_none())
    .then_some(slug)
}

fn permalink(id: &str) -> Result<Url> {
    let url = site_url(&format!("/strips/{id}/"))?;
    if strip_id(&url) != Some(id) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn upload(raw: &str) -> Option<Url> {
    let url = site_url(raw).ok()?;
    let path = url.path();
    if !path.starts_with("/wp-content/uploads/") {
        return None;
    }
    match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" => Some(url),
        _ => None,
    }
}

fn strip_card(id: &str, title: &str, image: Option<&str>, url: &str) -> Value {
    let mut result = card(id, title, image, url);
    result["authors"] = json!(["Souillon"]);
    result["status"] = json!("completed");
    result
}

fn archive_page(url: &Url) -> Option<usize> {
    if matches!(url.path(), "/" | "/strips/") {
        return Some(
            url.query_pairs()
                .find(|(name, _)| name == "paged")
                .map_or(Some(1), |(_, value)| value.parse().ok())?,
        );
    }
    url.path()
        .strip_prefix("/strips/page/")
        .or_else(|| url.path().strip_prefix("/page/"))?
        .trim_end_matches('/')
        .parse()
        .ok()
}

fn listing_url(query: Option<&str>, page: usize) -> Result<Url> {
    let path = match (query, page) {
        (None, 1) => "/strips/".into(),
        (None, _) => format!("/strips/page/{page}/"),
        (Some(_), 1) => "/".into(),
        (Some(_), _) => format!("/page/{page}/"),
    };
    let mut url = site_url(&path)?;
    if let Some(q) = query {
        url.query_pairs_mut()
            .append_pair("s", q)
            .append_pair("post_type", "strips");
    }
    Ok(url)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let query = if search {
        let q = query(v)?;
        if q.is_empty() {
            return Ok(port_support::items(vec![], None));
        }
        Some(q)
    } else {
        if arg(v, "listingId")? != "archive" {
            return Err("invalid_request");
        }
        None
    };
    let (url, page) = cursor_url(v, query)?;
    let doc = Node::parse(&port_support::get(url.as_str())?)?;
    let archive = doc.require(".archiveStrips--content")?;
    let mut cards = vec![];
    let mut seen = BTreeSet::new();
    for link in archive.all(".row > div > a[href]")? {
        let Some(node) = link.one(".stripItem--meta--title") else {
            continue;
        };
        let title = node.text()?;
        // WordPress adds this prefix to protected titles in both archive and search.
        if title.to_lowercase().starts_with("protégé") {
            continue;
        }
        let Ok(url) = site_url(&link.attr("href")?) else {
            continue;
        };
        let Some(id) = strip_id(&url) else { continue };
        if title.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        let image = link
            .one(".stripItem--thumbnail img")
            .and_then(|img| upload(&img.attr("src").ok()?));
        cards.push(strip_card(
            id,
            &title,
            image.as_ref().map(Url::as_str),
            url.as_str(),
        ));
    }

    // Keep the actual next URL from WP-PageNavi. Search archives may use either
    // /page/N/ or a paged query parameter, and protected-only pages can still advance.
    let next = doc
        .one(".wp-pagenavi a[rel=next]")
        .map(|link| -> Result<String> {
            let next = site_url(&link.attr("href")?)?;
            if archive_page(&next) != Some(page + 1)
                || next.fragment().is_some()
                || (query.is_none() && !next.path().starts_with("/strips/"))
                || query.is_some_and(|q| {
                    next.query_pairs()
                        .find(|(k, _)| k == "s")
                        .is_none_or(|(_, val)| val != q)
                        || !next
                            .query_pairs()
                            .any(|(k, val)| k == "post_type" && val == "strips")
                })
            {
                return Err("parse_error");
            }
            Ok(next.into())
        })
        .transpose()?;
    Ok(json!({"items":cards, "page":{"hasMore":next.is_some(), "nextCursor":next}}))
}

fn cursor_url(v: &Value, search: Option<&str>) -> Result<(Url, usize)> {
    let item = &v["args"]["page"]["cursor"];
    if item.is_null() {
        return Ok((listing_url(search, 1)?, 1));
    }
    let url = site_url(item.as_str().ok_or("invalid_request")?)?;
    let page = archive_page(&url)
        .filter(|p| (2..=100_000).contains(p))
        .ok_or("invalid_request")?;
    let source_params = url.query_pairs();
    let valid = if search.is_some() {
        matches!(url.path(), "/" | "/strips/")
            || url.path().starts_with("/page/")
            || url.path().starts_with("/strips/page/")
    } else {
        url.path().starts_with("/strips/page/") && url.query().is_none()
    };
    if !valid
        || url.fragment().is_some()
        || search.is_some_and(|q| {
            !source_params
                .clone()
                .any(|(key, value)| key == "s" && value == q)
                || !source_params
                    .clone()
                    .any(|(key, value)| key == "post_type" && value == "strips")
        })
    {
        return Err("invalid_request");
    }
    Ok((url, page))
}

struct Strip {
    title: String,
    date: Option<String>,
    description: Option<String>,
    url: Url,
    images: Vec<Url>,
}

fn read_strip(id: &str) -> Result<Strip> {
    let url = permalink(id)?;
    let doc = Node::parse(&port_support::get(url.as_str())?)?;
    if doc.one("form.post-password-form").is_some() {
        return Err("chapter_locked");
    }
    let content = doc.require("section.singleContent--strip")?;
    let mut images = vec![];
    for image in content.all("img")? {
        if let Some(url) = upload(&image.attr("src")?) {
            images.push(url);
        }
    }
    if images.is_empty() {
        return Err("chapter_unavailable");
    }
    let title = doc.require("h1.singleTitle")?.text()?;
    let date = doc
        .one(".singleContentDescription--date")
        .and_then(|n| n.attr("datetime").ok());
    let description = doc
        .one(".singleContentDescription--content")
        .and_then(|n| n.text().ok());
    Ok(Strip {
        title,
        date,
        description,
        url,
        images,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = arg(v, "mangaId")?;
    let strip = read_strip(id)?;
    let mut value = strip_card(
        id,
        &strip.title,
        Some(strip.images[0].as_str()),
        strip.url.as_str(),
    );
    if let Some(description) = strip.description {
        value["description"] = json!(description);
    }
    Ok(value)
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let strip = read_strip(id)?;
    Ok(vec![Episode {
        id: format!("strip:{id}"),
        title: strip.title,
        url: strip.url.into(),
        number: Some(1),
        pages: Some(strip.images.len()),
        published: strip.date,
    }])
}

fn pages(v: &Value) -> Result<Value> {
    let chapter = arg(v, "chapterId")?;
    let id = chapter.strip_prefix("strip:").ok_or("invalid_request")?;
    let strip = read_strip(id)?;
    let pages: Vec<_> = strip
        .images
        .into_iter()
        .enumerate()
        .map(|(i, image)| port_support::page(i, chapter, image))
        .collect();
    Ok(json!({"chapterId":chapter, "pages":pages}))
}
