const CHANNELS: [(&str, &str); 5] = [
    ("latest", "news"),
    ("idols", "unit"),
    ("actresses", "actress"),
    ("gravure", "gravureidol"),
    ("voice", "voice"),
];

fn allowed_image_host(host: &str) -> bool {
    host == "www.girlsnews.tv"
}

fn same_site(raw: &str) -> Result<Url> {
    let mut url = port_support::absolute(BASE, raw)?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !matches!(url.host_str(), Some("girlsnews.tv" | "www.girlsnews.tv"))
    {
        return Err("invalid_request");
    }
    // The site emits both its apex and WWW aliases. WWW is the published
    // home origin and serves these exact same article and image paths.
    url.set_host(Some("www.girlsnews.tv"))
        .map_err(|_| "invalid_request")?;
    Ok(url)
}

fn picture(raw: &str) -> Result<Url> {
    let url = same_site(raw)?;
    if !(url.path().starts_with("/reimage/") || url.path().starts_with("/wp-content/uploads/"))
        || url.fragment().is_some()
        || !is_picture(&url)
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn post(path: &str) -> Result<&str> {
    let path = path.strip_prefix('/').unwrap_or(path).trim_end_matches('/');
    let (section, id) = path.split_once('/').ok_or("invalid_request")?;
    if !section.is_empty()
        && section.len() <= 64
        && section
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        && (1..=12).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
    {
        Ok(path)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut results = Vec::new();
    for (id, _) in CHANNELS {
        results.push(listing(r, id, &format!("listing.{id}"))?);
    }
    Ok(json!({"listings":results}))
}

fn filters(r: &[u8]) -> Result<Value> {
    if !koma_source_sdk::source_protocol::feature(r, b"source_filter_scope_header_v1") {
        return Ok(json!({"filters":[],"useSearchForFilters":false}));
    }
    let mut names = alloc::vec![label(r, "filter.all")?];
    for (id, _) in CHANNELS {
        names.push(label(r, &format!("listing.{id}"))?);
    }
    let ids = core::iter::once("").chain(CHANNELS.into_iter().map(|(id, _)| id));
    let opts: Vec<_> = ids.zip(names.iter().map(String::as_str)).collect();
    Ok(
        json!({"filters":[port_support::select("category", &label(r,"filter.category")?, "search", &opts)],"useSearchForFilters":false}),
    )
}

fn cards(doc: &Node, selector: &str) -> Result<Vec<Value>> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(selector)? {
        let Ok(url) = same_site(&card.attr("href")?) else {
            continue;
        };
        let Ok(key) = post(url.path()) else { continue };
        let title = card
            .attr("title")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| card.one("h2").and_then(|n| n.text().ok()))
            .unwrap_or_default();
        if title.trim().is_empty() || !seen.insert(key.to_string()) {
            continue;
        }
        let Some(cover) = card
            .one("img[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s).ok())
        else {
            continue;
        };
        let mut row = item(&format!("gn:{key}"), &title, cover.as_str());
        row["url"] = json!(url.as_str());
        row["status"] = json!("completed");
        result.push(row);
    }
    Ok(result)
}

fn channel(id: &str) -> Result<&'static str> {
    CHANNELS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, category)| *category)
        .ok_or("invalid_request")
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let q = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let mut url = if q.is_empty() {
        let id = if search {
            "latest"
        } else {
            args["listingId"].as_str().unwrap_or("latest")
        };
        same_site(&format!("/category/{}", channel(id)?))?
    } else {
        same_site("/")?
    };
    if page > 1 {
        let path = format!("{}/page/{page}", url.path().trim_end_matches('/'));
        url.set_path(&path);
    }
    if !q.is_empty() {
        url.query_pairs_mut().append_pair("s", q);
        match args["filters"].get("category") {
            None => (),
            Some(filter) => {
                let id = filter.as_str().ok_or("invalid_request")?;
                if !id.is_empty() {
                    url.query_pairs_mut()
                        .append_pair("category_name", channel(id)?);
                }
            }
        }
    }
    let body = match http(url.as_str()) {
        Err("not_found") if !q.is_empty() || page > 1 => return Ok(list_out(Vec::new(), None)),
        response => response?,
    };
    let doc = Node::parse(&body)?;
    let rows = cards(&doc, ".main_colum .arrival > a[href]")?;
    let tail = format!("/page/{}", page + 1);
    let next = doc.all(".main_colum a[href*='/page/']")?.iter().any(|a| {
        a.attr("href")
            .ok()
            .and_then(|s| same_site(&s).ok())
            .is_some_and(|u| u.path().trim_end_matches('/').ends_with(&tail))
    });
    Ok(list_out(rows, next.then_some(page + 1)))
}

fn home(r: &[u8]) -> Result<Value> {
    let doc = Node::parse(&http(&format!("{BASE}/"))?)?;
    let mut sections = Vec::new();
    // These are the site's separately curated front-page blocks.
    for id in ["latest", "idols", "gravure", "voice", "actresses"] {
        let selector = format!(".main_colum .notice.{} .arrival > a[href]", channel(id)?);
        let rows = cards(&doc, &selector)?;
        if !rows.is_empty() {
            sections.push(json!({"id":id,"title":label(r,&format!("listing.{id}"))?,"kind":"mangaList","listingId":id,"items":rows}));
        }
    }
    if sections.is_empty() {
        return Err("parse_error");
    }
    Ok(json!({"sections":sections}))
}

fn article(prefix: &str, id: &str) -> Result<(String, Node, String)> {
    let slug = post(id.strip_prefix(prefix).ok_or("invalid_request")?)?;
    let url = format!("{BASE}/{slug}");
    let doc = Node::parse(&http(&url)?)?;
    let title = doc
        .require(".entry h1")
        .or_else(|_| doc.require("h1"))?
        .text()?;
    Ok((url, doc, title))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    for node in doc.all(".content_text a.single_image[href]")? {
        let Ok(u) = picture(&node.attr("href")?) else {
            continue;
        };
        if seen.insert(u.to_string()) {
            images.push(u);
        }
    }
    Ok(images)
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("gn:", id)?;
    let image = photos(&doc)?.into_iter().next();
    let mut row = item(id, &title, image.as_ref().map_or("", Url::as_str));
    row["url"] = json!(url);
    row["status"] = json!("completed");
    if let Some(d) = doc
        .one("meta[property='og:description']")
        .and_then(|n| n.attr("content").ok())
    {
        row["description"] = json!(d);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("gn:", id)?;
    let count = photos(&doc)?.len();
    let key = id.strip_prefix("gn:").ok_or("invalid_request")?;
    if count == 0 {
        return Ok(Vec::new());
    }
    Ok(alloc::vec![C {
        id: format!("gn-gallery:{key}"),
        title,
        url,
        order: 0,
        count: Some(count)
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, doc, _) = article("gn-gallery:", id)?;
    Ok(photos(&doc)?
        .into_iter()
        .enumerate()
        .map(|(n, src)| page_value(id, &n.to_string(), n, src.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
