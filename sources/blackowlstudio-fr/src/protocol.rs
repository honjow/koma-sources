const INDEX: &str = "/portfolio-cosplays/";
const PAGE_SIZE: usize = 8;

fn allowed_image_host(host: &str) -> bool {
    host == "www.blackowlstudio.com"
}

fn asset(s: &str) -> Option<String> {
    let u = image_url(s).ok()?;
    (u.path().starts_with("/wp-content/uploads/")
        && u.query().is_none()
        && u.fragment().is_none()
        && is_picture(&u))
    .then(|| u.to_string())
}

fn work_id(id: &str) -> Result<&str> {
    if id.len() <= 128
        && !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        Ok(id)
    } else {
        Err("invalid_request")
    }
}

fn work_url(id: &str) -> Result<String> {
    Ok(format!("{BASE}/portfolio/{}/", work_id(id)?))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r, "popular", "listing.archive")?, listing(r, "latest", "listing.latest")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "order",
            "filter.order",
            &[
                ("", "filter.default"),
                ("reverse", "filter.alt"),
                ("latest", "filter.date"),
            ],
        )?],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let order = if search {
        filter_value(v, "order", &["reverse", "latest"])?
    } else {
        match v["args"]["listingId"].as_str() {
            Some("latest") => "latest",
            None | Some("popular") => "",
            _ => return Err("invalid_request"),
        }
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let root = Node::parse(&http(&format!("{BASE}{INDEX}"))?)?;
    let cards = root.all(".portfolio-grid article > a[href]")?;
    if cards.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for card in cards {
        let link = card.attr("href")?;
        let prefix = format!("{BASE}/portfolio/");
        let Some(id) = link.strip_prefix(&prefix).and_then(|s| s.strip_suffix('/')) else {
            continue;
        };
        let title = text(&card, "h2").trim().to_string();
        if work_id(id).is_err() || title.is_empty() || !title.to_lowercase().contains(&q) {
            continue;
        }
        let cover = card.one("img").and_then(|img| {
            img.attr("data-lazy-src")
                .ok()
                .and_then(|s| asset(&s))
                .or_else(|| img.attr("src").ok().and_then(|s| asset(&s)))
        });
        if let Some(cover) = cover {
            if seen.insert(id.to_string()) {
                let mut row = item(id, &title, &cover);
                row["tags"] = json!(["Cosplay"]);
                rows.push(row);
            }
        }
    }
    match order {
        "latest" if !rows.is_empty() => sort_by_publication(&mut rows)?,
        "reverse" => rows.reverse(),
        _ => (),
    }
    browse_page(v, rows, PAGE_SIZE)
}

fn sort_by_publication(rows: &mut [Value]) -> Result<()> {
    // WordPress exposes all portfolio categories in REST. Keep the set of
    // slugs selected by the public Cosplays page and use REST only for dates.
    let mut dates = alloc::collections::BTreeMap::new();
    for batch in rows.chunks(40) {
        let slugs = batch
            .iter()
            .filter_map(|r| r["id"].as_str())
            .collect::<Vec<_>>()
            .join(",");
        let url =
            format!("{BASE}/wp-json/wp/v2/portfolio?slug={slugs}&per_page=40&_fields=slug,date");
        let data: Value = serde_json::from_str(&http(&url)?).map_err(|_| "parse_error")?;
        for row in data.as_array().ok_or("parse_error")? {
            if let (Some(slug), Some(date)) = (row["slug"].as_str(), row["date"].as_str()) {
                dates.insert(slug.to_string(), date.to_string());
            }
        }
    }
    rows.sort_by(|a, b| {
        let date = |item: &Value| item["id"].as_str().and_then(|slug| dates.get(slug));
        date(b).cmp(&date(a))
    });
    Ok(())
}

fn gallery(root: &Node) -> Result<(String, Vec<String>)> {
    let cover = root
        .require("main.single-portfolio a[data-fancybox='thumbnail']")?
        .attr("href")?;
    let cover = asset(&cover).ok_or("parse_error")?;
    let mut pages = vec![cover.clone()];
    let mut seen = BTreeSet::new();
    seen.insert(cover.clone());
    for a in root.all("main.single-portfolio a[data-fancybox='gallery'][href]")? {
        if let Some(url) = asset(&a.attr("href")?) {
            if seen.insert(url.clone()) {
                pages.push(url);
            }
        }
    }
    if pages.len() < 2 {
        return Err("chapter_unavailable");
    }
    Ok((cover, pages))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let url = work_url(id)?;
    let root = Node::parse(&http(&url)?)?;
    let info = root.require(".portfolio-infos")?;
    let title = text(&info, "h1");
    if title.trim().is_empty() {
        return Err("not_found");
    }
    let (cover, _) = gallery(&root)?;
    let mut m = item(id, &title, &cover);
    m["url"] = json!(url);
    m["description"] = json!(info.text()?);
    m["authors"] = json!(["Black Owl Studio"]);
    m["status"] = json!("completed");
    let series = text(&info, "h2");
    m["tags"] = if series.trim().is_empty() {
        json!(["Cosplay"])
    } else {
        json!(["Cosplay", series])
    };
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let url = work_url(id)?;
    let root = Node::parse(&http(&url)?)?;
    let (_, pages) = gallery(&root)?;
    let title = text(&root, ".portfolio-infos h1");
    Ok(vec![C {
        id: id.to_string(),
        title,
        url,
        order: 0,
        count: Some(pages.len()),
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let root = Node::parse(&http(&work_url(id)?)?)?;
    let (_, pages) = gallery(&root)?;
    Ok(pages
        .iter()
        .enumerate()
        .map(|(i, url)| page_value(id, &(i + 1).to_string(), i, url))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = asset(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url,"headers":image_headers()}))
}
