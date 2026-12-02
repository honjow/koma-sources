const NEWS: &str = "/category/news/cosplay/latest/";
const REPORTS: &str = "/category/report/cosplay/latest/";
const COVERAGE: [(&str, &str); 2] = [("", "filter.all"), ("gallery", "filter.collection")];

fn allowed_image_host(host: &str) -> bool {
    host == "animeanime.jp"
}

fn picture(value: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(BASE, value)?.as_str())?;
    if !url.path().starts_with("/imgs/") || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn decimal(s: &str, low: usize, high: usize) -> bool {
    (low..=high).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

fn article_id(path: &str) -> Result<&str> {
    let id = path
        .strip_prefix("/article/")
        .and_then(|s| s.strip_suffix(".html"))
        .ok_or("invalid_request")?;
    let mut parts = id.split('/');
    let valid = [(4, 4), (2, 2), (2, 2), (1, 10)]
        .into_iter()
        .all(|(lo, hi)| parts.next().is_some_and(|part| decimal(part, lo, hi)));
    if !valid || parts.next().is_some() {
        return Err("invalid_request");
    }
    Ok(id)
}

fn article_url(prefix: &str, id: &str) -> Result<String> {
    let id = id.strip_prefix(prefix).ok_or("invalid_request")?;
    let path = format!("/article/{id}.html");
    article_id(&path)?;
    Ok(format!("{BASE}{path}"))
}

fn announced_gallery(title: &str) -> bool {
    title
        .rsplit_once("【写真")
        .and_then(|(_, suffix)| suffix.split_once("枚】"))
        .and_then(|(n, _)| n.parse::<usize>().ok())
        .is_some_and(|n| n > 1)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r, "latest", "listing.latest")?,
        listing(r, "reports", "listing.reports")?,
    ]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, COVERAGE[0].1)?;
    let gallery = label(r, COVERAGE[1].1)?;
    let news = label(r, "listing.latest")?;
    let reports = label(r, "listing.reports")?;
    Ok(json!({"filters":[
        port_support::select("section", &label(r, "filter.section")?, "search",
            &[("", &news), ("reports", &reports)]),
        port_support::select("coverage", &label(r, "filter.coverage")?, "search",
            &[("", &all), ("gallery", &gallery)]),
    ],"useSearchForFilters":false}))
}

fn archive(path: &str, page: usize) -> Result<(Vec<Value>, bool)> {
    let doc = Node::parse(&http(&format!("{BASE}{path}?page={page}"))?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(".news-list > .item > a.link[href^='/article/']")? {
        let href = card.attr("href")?;
        let Ok(id) = article_id(&href) else { continue };
        let Some(title) = card
            .one(".title")
            .and_then(|x| x.text().ok())
            .filter(|x| !x.is_empty())
        else {
            continue;
        };
        let Some(cover) = card
            .one("img[src]")
            .and_then(|x| x.attr("src").ok())
            .and_then(|x| picture(&x).ok())
        else {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        }
        let mut row = item(&format!("aa:{id}"), &title, cover.as_str());
        row["url"] = json!(format!("{BASE}{href}"));
        row["status"] = json!("completed");
        items.push(row);
    }
    Ok((items, doc.one(".paging-next a[href]").is_some()))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    // News and reports are separate publisher archives. Default search still
    // uses news, and selecting reports keeps the same bounded search depth.
    let path = if search {
        match &args["filters"]["section"] {
            Value::Null => NEWS,
            Value::String(section) if section.is_empty() => NEWS,
            Value::String(section) if section == "reports" => REPORTS,
            _ => return Err("invalid_request"),
        }
    } else {
        match &args["listingId"] {
            Value::Null => NEWS,
            Value::String(id) if id == "latest" => NEWS,
            Value::String(id) if id == "reports" => REPORTS,
            _ => return Err("invalid_request"),
        }
    };
    let coverage = if search {
        port_support::filter(args, "coverage", &COVERAGE)?
    } else {
        ""
    };
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    if query.is_empty() && coverage.is_empty() {
        let (rows, next) = archive(path, page)?;
        return Ok(list_out(rows, next.then_some(page + 1)));
    }
    // Scope title search to the publisher's cosplay archive. The site's
    // generic search facility does not provide a stable category query.
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for n in 1..=5 {
        let (rows, next) = archive(path, n)?;
        items.extend(rows.into_iter().filter(|row| {
            row["title"].as_str().is_some_and(|s| {
                s.to_lowercase().contains(&query) && (coverage.is_empty() || announced_gallery(s))
            }) && row["id"]
                .as_str()
                .is_some_and(|s| seen.insert(s.to_string()))
        }));
        if !next {
            break;
        }
    }
    let start = (page - 1) * 18;
    let next = (items.len() > start + 18).then_some(page + 1);
    Ok(list_out(
        items.into_iter().skip(start).take(18).collect(),
        next,
    ))
}

fn article(prefix: &str, id: &str) -> Result<(String, Node, String)> {
    let url = article_url(prefix, id)?;
    let doc = Node::parse(&http(&url)?)?;
    let title = doc.require("h1.head")?.text()?;
    if [NEWS, REPORTS]
        .iter()
        .all(|path| doc.one(&format!("a[href='{path}']")).is_none())
    {
        return Err("not_found");
    }
    Ok((url, doc, title))
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|x| x.attr("content").ok())
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("aa:", id)?;
    let image = meta(&doc, "image").and_then(|x| picture(&x).ok());
    let mut row = item(id, &title, image.as_ref().map_or("", Url::as_str));
    row["url"] = json!(url);
    row["status"] = json!("completed");
    row["description"] = json!(meta(&doc, "description").unwrap_or_default());
    if let Some(author) = doc
        .one(".author .name")
        .and_then(|x| x.text().ok())
        .filter(|x| !x.is_empty())
    {
        row["authors"] = json!([author]);
    }
    row["tags"] = json!(["コスプレ"]);
    Ok(row)
}

fn photos(doc: &Node, article: &str) -> Result<Vec<(String, Url)>> {
    let prefix = format!("/article/img/{article}/");
    let mut seen = BTreeSet::new();
    let mut photos = Vec::new();
    // The full gallery repeats the quick strip's first eight items. Use
    // stable media IDs in viewer order and exclude related article galleries.
    for link in doc.all("ul.thumb-list a[href]")? {
        let href = link.attr("href")?;
        let Some(photo) = href
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(".html"))
        else {
            continue;
        };
        if !decimal(photo, 1, 12) || !seen.insert(photo.to_string()) {
            continue;
        }
        photos.push((
            photo.to_string(),
            picture(&format!("/imgs/zoom/{photo}.jpg"))?,
        ));
    }
    if photos.is_empty() {
        // A few stories contain only their editorial lead photograph.
        if let Some(image) = meta(doc, "image").and_then(|x| picture(&x).ok()) {
            photos.push(("lead".into(), image));
        }
    }
    Ok(photos)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("aa:", id)?;
    let key = id.strip_prefix("aa:").ok_or("invalid_request")?;
    let count = photos(&doc, key)?.len();
    if count == 0 {
        return Ok(Vec::new());
    }
    Ok(alloc::vec![C {
        id: format!("aa-gallery:{key}"),
        title,
        url,
        order: 0,
        count: Some(count)
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, doc, _) = article("aa-gallery:", id)?;
    let key = id.strip_prefix("aa-gallery:").ok_or("invalid_request")?;
    Ok(photos(&doc, key)?
        .into_iter()
        .enumerate()
        .map(|(n, (media, url))| page_value(id, &media, n, url.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
