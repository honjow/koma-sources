const WORK: &str = "zerostudio:work:";
const CHAPTER: &str = "zerostudio:chapter:";
const MEDIA: &str = "pub-0d950852c1b24118b76198710040037c.r2.dev";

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
                ("irregular", "filter.irregular"),
            ],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, MEDIA | "0studiohk.com")
}

fn picture(raw: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.fragment().is_none() && u.path().starts_with("/wp-content/uploads/") && is_picture(&u))
        .then_some(u)
}

fn url_key(raw: &str, key: &str) -> Option<u64> {
    let u = port_support::absolute(BASE, raw).ok()?;
    if u.origin().ascii_serialization() != BASE || u.path() != "/comic/" || u.fragment().is_some() {
        return None;
    }
    let mut pairs = u.query_pairs().filter(|(k, _)| k == key);
    let id = positive(&pairs.next()?.1)?;
    pairs.next().is_none().then_some(id)
}

fn work_url(id: u64) -> String {
    format!("{BASE}/comic/?ch_series={id}")
}

fn page_url(id: u64, page: usize) -> String {
    format!("{BASE}/comic/?ch_episode={id}&ch_page={page}")
}

fn cards() -> Result<Vec<Value>> {
    let doc = Node::parse(&http(&format!("{BASE}/comic/"))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".ch-grid a.ch-tile")?
        .into_iter()
        .filter_map(|node| {
            let id = url_key(&node.attr("href").ok()?, "ch_series")?;
            let title = text(&node, "strong");
            if title.is_empty() || !seen.insert(id) {
                return None;
            }
            let cover = picture(&attr(&node, "img", "src"));
            let mut row = item(
                &format!("{WORK}{id}"),
                &title,
                cover.as_ref().map_or("", Url::as_str),
            );
            let publication = text(&node, ".ch-series-status");
            row["status"] = json!(match publication.as_str() {
                "連載中" | "不定期更新" => "ongoing",
                "已完結" | "完結" => "completed",
                _ => "unknown",
            });
            row["sourcePublication"] = json!(match publication.as_str() {
                "不定期更新" => "irregular",
                "連載中" => "ongoing",
                _ => "",
            });
            row["url"] = json!(work_url(id));
            Some(row)
        })
        .collect())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search && !matches!(v["args"]["listingId"].as_str(), None | Some("catalog")) {
        return Err("invalid_request");
    }
    let status = if search {
        filter_value(v, "status", &["ongoing", "irregular"])?
    } else {
        ""
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let items = cards()?
        .into_iter()
        .filter_map(|mut row| {
            if (!status.is_empty() && row["sourcePublication"] != status)
                || !row["title"]
                    .as_str()
                    .is_some_and(|t| t.to_lowercase().contains(&q))
            {
                return None;
            }
            row.as_object_mut()?.remove("sourcePublication");
            Some(row)
        })
        .collect();
    browse_page(v, items, 8)
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let url = work_url(id);
    let doc = Node::parse(&http(&url)?)?;
    let title = doc.require(".ch-series-head h2")?.text()?;
    let image = picture(&attr(&doc, ".ch-series-cover", "src"));
    let mut row = item(
        &format!("{WORK}{id}"),
        &title,
        image.as_ref().map_or("", Url::as_str),
    );
    row["url"] = json!(url);
    let parts: Vec<String> = doc
        .all(".ch-series-details p")?
        .into_iter()
        .filter_map(|node| node.text().ok())
        .filter(|t| !t.is_empty())
        .collect();
    if !parts.is_empty() {
        row["description"] = json!(parts.join("\n\n"));
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let doc = Node::parse(&http(&work_url(work_id(v)?))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".ch-episodes a.ch-episode-link")?
        .into_iter()
        .filter_map(|node| {
            let id = url_key(&node.attr("href").ok()?, "ch_episode")?;
            let title = text(&node, ".ch-episode-heading strong");
            if title.is_empty() || !seen.insert(id) {
                return None;
            }
            let count = text(&node, ".ch-episode-count")
                .split_whitespace()
                .find_map(|s| s.parse::<usize>().ok())
                .filter(|n| *n > 0);
            Some((id, title, count))
        })
        .enumerate()
        .map(|(order, (id, title, count))| C {
            id: format!("{CHAPTER}{id}"),
            title,
            url: page_url(id, 1),
            order,
            count,
        })
        .collect())
}

fn reader_document(id: u64, page: usize) -> Result<(Node, usize)> {
    let doc = Node::parse(&http(&page_url(id, page))?)?;
    let counter = text(&doc, ".ch-reader-title p");
    let (current, total) = counter.split_once('/').ok_or("chapter_unavailable")?;
    let current = current
        .split_whitespace()
        .find_map(|s| s.parse::<usize>().ok());
    let total = total
        .split_whitespace()
        .find_map(|s| s.parse::<usize>().ok())
        .filter(|n| *n >= page && *n <= 1000)
        .ok_or("chapter_unavailable")?;
    if current != Some(page) {
        return Err("chapter_unavailable");
    }
    Ok((doc, total))
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    // The first page provides the total. Image resolution stays per page.
    let (_, count) = reader_document(id, 1)?;
    Ok((0..count)
        .map(|i| page_value(chapter, &(i + 1).to_string(), i, &page_url(id, i + 1)))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    if let Some(u) = picture(raw) {
        return Ok(json!({"url":u.as_str(),"headers":image_headers()}));
    }
    let id = url_key(raw, "ch_episode").ok_or("invalid_request")?;
    let page = url_key(raw, "ch_page")
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n <= 1000)
        .ok_or("invalid_request")?;
    if raw != page_url(id, page) {
        return Err("invalid_request");
    }
    let (doc, _) = reader_document(id, page)?;
    let u = picture(&attr(&doc, ".ch-comic-image img", "src")).ok_or("chapter_unavailable")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
