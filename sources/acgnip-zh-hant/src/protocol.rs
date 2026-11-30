const WORK: &str = "acgnip:work:";
const CHAPTER: &str = "acgnip:chapter:";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"catalog","listing.catalog")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "status",
            "filter.status",
            &[
                ("", "filter.all"),
                ("ongoing", "filter.ongoing"),
                ("completed", "filter.completed"),
            ],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "www.acgnip.com" | "image.acgnip.com")
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    let path = u.path();
    let allowed = match u.host_str() {
        Some("www.acgnip.com") => path.strip_prefix("/image/url/").is_some_and(|signature| {
            !signature.is_empty()
                && signature.len() <= 384
                && signature
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'=' | b'-' | b'_'))
        }),
        Some("image.acgnip.com") => path.starts_with("/images/") && is_picture(&u),
        _ => false,
    };
    (allowed && u.fragment().is_none() && u.query().is_none()).then_some(u)
}

fn route_id(path: &str, prefix: &str) -> Option<u64> {
    positive(path.strip_prefix(prefix)?.split('/').next()?)
}

fn status(text: &str) -> &'static str {
    if text.starts_with("已完結") {
        "completed"
    } else if text.starts_with("連載") {
        "ongoing"
    } else {
        "unknown"
    }
}

fn catalogue_page(page: usize) -> Result<(Vec<Value>, bool)> {
    let doc = Node::parse(&http(&format!("{BASE}/list?page={page}"))?)?;
    let nodes = doc.all("a[data-aid][href^='/detail/']")?;
    let full = nodes.len() == 20;
    let mut seen = BTreeSet::new();
    let rows = nodes
        .into_iter()
        .filter_map(|node| {
            let id = route_id(&node.attr("href").ok()?, "/detail/")?;
            let title = text(&node, ".publish-title");
            if title.is_empty() || !seen.insert(id) {
                return None;
            }
            let cover = picture(&attr(&node, ".publish-cover img", "src"));
            let mut row = item(
                &format!("{WORK}{id}"),
                &title,
                cover.as_ref().map_or("", Url::as_str),
            );
            let meta = text(&node, ".publish-list-detail li:nth-child(1)");
            let author = meta.split('/').next().unwrap_or("").trim();
            if !author.is_empty() {
                row["authors"] = json!([author]);
            }
            row["status"] = json!(status(&text(&node, ".publish-list-detail li:nth-child(2)")));
            row["url"] = json!(format!("{BASE}/detail/{id}"));
            Some(row)
        })
        .collect();
    Ok((rows, full))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search {
        if !matches!(v["args"]["listingId"].as_str(), None | Some("catalog")) {
            return Err("invalid_request");
        }
        let page = pg(v)?;
        let (items, full) = catalogue_page(page)?;
        return Ok(list_out(items, full.then_some(page + 1)));
    }
    // The site has no comic-only search endpoint. Filter its public two-page
    // list, without falling back to the site's mixed news/novel routes.
    let wanted = filter_value(v, "status", &["ongoing", "completed"])?;
    let q = search_term(v);
    let mut matches = Vec::new();
    let mut seen = BTreeSet::new();
    for page in 1..=10 {
        let (items, full) = catalogue_page(page)?;
        for row in items {
            let id = row["id"].as_str().unwrap_or_default();
            if (wanted.is_empty() || row["status"] == wanted)
                && row["title"]
                    .as_str()
                    .is_some_and(|s| s.to_lowercase().contains(&q))
                && seen.insert(id.to_string())
            {
                matches.push(row);
            }
        }
        if !full {
            return browse_page(v, matches, 12);
        }
    }
    Err("result_too_large")
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let url = format!("{BASE}/detail/{id}");
    let doc = Node::parse(&http(&url)?)?;
    let path = attr(&doc, "a[href^='/chapters/']", "href");
    if route_id(&path, "/chapters/") != Some(id) {
        return Err("not_found");
    }
    let title = doc.require("h1.publish-title")?.text()?;
    let image = picture(&attr(&doc, ".publish-info .publish-cover img", "src"));
    let mut row = item(
        &format!("{WORK}{id}"),
        &title,
        image.as_ref().map_or("", Url::as_str),
    );
    row["url"] = json!(url);
    let author = text(&doc, ".publish-info .publish-author");
    if !author.is_empty() {
        row["authors"] = json!([author]);
    }
    let description = text(&doc, ".publish-section .intro");
    if !description.is_empty() {
        row["description"] = json!(description);
    }
    for li in doc.all(".publish-info-detail li")? {
        if let Ok(label) = li.text() {
            let value = status(&label);
            if value != "unknown" {
                row["status"] = json!(value);
                break;
            }
        }
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let work = work_id(v)?;
    let doc = Node::parse(&http(&format!("{BASE}/chapters/{work}"))?)?;
    let mut seen = BTreeSet::new();
    let chapters = doc
        .all("a.btn-chapter[href^='/chapter/']")?
        .into_iter()
        .filter_map(|node| {
            let id = route_id(&node.attr("href").ok()?, "/chapter/")?;
            let title = node.text().ok()?;
            (!title.is_empty() && seen.insert(id)).then_some((id, title))
        })
        .enumerate()
        .map(|(order, (id, title))| C {
            id: format!("{CHAPTER}{id}"),
            title,
            url: format!("{BASE}/chapter/{id}/"),
            order,
            count: None,
        })
        .collect();
    Ok(chapters)
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    let doc = Node::parse(&http(&format!("{BASE}/chapter/{id}/"))?)?;
    if attr(&doc, ".chapter-title", "data-chid")
        .parse::<u64>()
        .ok()
        != Some(id)
    {
        return Err("chapter_unavailable");
    }
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".chapter-content .ac-images > li img")?
        .into_iter()
        .filter_map(|img| {
            // After the initial pages, the public lazy-loader uses the
            // signed URL in data-original and leaves a placeholder in src.
            let u = img
                .attr("data-original")
                .ok()
                .and_then(|s| picture(&s))
                .or_else(|| img.attr("src").ok().and_then(|s| picture(&s)))?;
            seen.insert(u.to_string()).then_some(u)
        })
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
