fn allowed_image_host(host: &str) -> bool {
    host == "nikkangecchan.jp"
}

fn text_at(doc: &Node, css: &str) -> Option<String> {
    doc.one(css)?.text().ok().filter(|s| !s.is_empty())
}

fn work(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn episode(id: &str) -> bool {
    (1..=8).contains(&id.len()) && id != "0" && id.bytes().all(|c| c.is_ascii_digit())
}

fn site_url(path: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, path)?;
    if u.scheme() != "https"
        || u.host_str() != Some("nikkangecchan.jp")
        || u.port().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u)
}

fn picture(s: &str) -> Result<Url> {
    let u = site_url(s)?;
    let tail = u
        .path()
        .strip_prefix("/comics/")
        .and_then(|p| p.strip_suffix("/image"))
        .ok_or("invalid_request")?;
    let (id, n) = tail
        .split_once('/')
        .map_or((tail, None), |(x, y)| (x, Some(y)));
    if !work(id) || n.is_some_and(|s| !episode(s)) {
        return Err("invalid_request");
    }
    Ok(u)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "catalogue", "listing.catalogue")?]}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let args = &v["args"];
    if !search && !matches!(args["listingId"].as_str(), None | Some("catalogue")) {
        return Err("invalid_request");
    }
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    let doc = Node::parse(&http(BASE)?)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(".contentInner > figure")? {
        let Some(anchor) = card.one(".imgBox a[href]") else {
            continue;
        };
        let Ok(u) = site_url(&anchor.attr("href")?) else {
            continue;
        };
        let Some(id) = u.path().strip_prefix("/comics/").filter(|s| work(s)) else {
            continue;
        };
        let Some(title) = text_at(&card, ".detailBox h3") else {
            continue;
        };
        let author = text_at(&card, ".detailBox .author").unwrap_or_default();
        if !(query.is_empty()
            || title.to_lowercase().contains(&query)
            || author.to_lowercase().contains(&query))
            || !seen.insert(id.to_string())
        {
            continue;
        }
        let img = anchor
            .one("img[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s).ok());
        let mut row = item(id, &title, img.as_ref().map_or("", Url::as_str));
        row["url"] = json!(u.as_str());
        if !author.is_empty() {
            row["authors"] = json!([author]);
        }
        rows.push(row);
    }
    let start = (p - 1) * 8;
    let next = (rows.len() > start + 8).then_some(p + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(8).collect(),
        next,
    ))
}

fn work_doc(id: &str) -> Result<(Url, Node)> {
    if !work(id) {
        return Err("invalid_request");
    }
    let u = site_url(&format!("/comics/{id}"))?;
    let dom = Node::parse(&http(u.as_str())?)?;
    Ok((u, dom))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (url, doc) = work_doc(id)?;
    let title = text_at(&doc, "#comicDetail .detailBox h3").ok_or("parse_error")?;
    let image = picture(&format!("/comics/{id}/image"))?;
    let mut row = item(id, &title, image.as_str());
    row["url"] = json!(url.as_str());
    if let Some(author) = text_at(&doc, "#comicDetail .detailBox .author") {
        row["authors"] = json!([author]);
    }
    if let Some(summary) = text_at(&doc, "#comicDetail .description") {
        row["description"] = json!(summary);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (_, doc) = work_doc(id)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    let prefix = format!("/comics/{id}/");
    for node in doc.all(".episodeBox")? {
        let Some(img) = node.one(".episode-page[data-src]") else {
            continue;
        };
        let Ok(url) = picture(&img.attr("data-src")?) else {
            continue;
        };
        let Some(n) = url
            .path()
            .strip_prefix(&prefix)
            .and_then(|p| p.strip_suffix("/image"))
            .filter(|s| episode(s))
        else {
            continue;
        };
        if !seen.insert(n.to_string()) {
            continue;
        }
        let number = text_at(&node, ".episodeTitle").unwrap_or_else(|| n.to_string());
        let raw_title = img.attr("data-title").unwrap_or_default();
        let title = raw_title.split('|').next().unwrap_or("").trim();
        let title = if title.is_empty() || title == number {
            number
        } else {
            format!("{number} {title}")
        };
        rows.push(C {
            id: format!("{id}:{n}"),
            title,
            url: site_url(&format!("{prefix}{n}"))?.to_string(),
            order: rows.len(),
            count: Some(1),
        });
    }
    Ok(rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (book, n) = id.split_once(':').ok_or("invalid_request")?;
    if !work(book) || !episode(n) {
        return Err("invalid_request");
    }
    // The episode card already exposes the one image at this stable route.
    let u = picture(&format!("/comics/{book}/{n}/image"))?;
    Ok(alloc::vec![page_value(id, "image", 0, u.as_str())])
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    let path = u.path().strip_suffix("/image").ok_or("invalid_request")?;
    let mut headers = image_headers();
    headers["Referer"] = json!(site_url(path)?.as_str());
    Ok(json!({"url":u.as_str(),"headers":headers}))
}
