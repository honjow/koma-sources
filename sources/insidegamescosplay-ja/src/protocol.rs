const CATEGORIES: [(&str, &str); 3] = [
    ("", "filter.all"),
    ("event", "filter.event"),
    ("tokushu", "filter.feature"),
];

fn allowed_image_host(host: &str) -> bool {
    host == "www.inside-games.jp"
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

fn photo_count(title: &str) -> Option<usize> {
    let (_, count) = title.rsplit_once("【写真")?;
    count.split_once("枚】")?.0.parse().ok().filter(|n| *n > 0)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r, "latest", "listing.archive")?,
        listing(r, "event", "filter.event")?,
        listing(r, "tokushu", "filter.feature")?
    ]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, CATEGORIES[0].1)?;
    let event = label(r, CATEGORIES[1].1)?;
    let feature = label(r, CATEGORIES[2].1)?;
    Ok(search_filters(alloc::vec![port_support::select(
        "category",
        &label(r, "filter.category")?,
        "search",
        &[("", &all), ("event", &event), ("tokushu", &feature)]
    )]))
}

fn archive(page: usize, category: &str) -> Result<(Vec<Value>, bool)> {
    let path = if category.is_empty() {
        "/category/cosplay/latest/".to_string()
    } else {
        format!("/category/cosplay/{category}/latest/")
    };
    let doc = Node::parse(&http(&format!("{BASE}{path}?page={page}"))?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all("div.news-list > .item--cate-cosplay")? {
        let Some(link) = card.one("a.link[href^='/article/']") else {
            continue;
        };
        let Some(head) = card.one(".title") else {
            continue;
        };
        let title = head.text()?;
        // The editorial category mixes photo features and announcements.
        // Only cards with a published photo count represent a gallery.
        if photo_count(&title).is_none() {
            continue;
        }
        let href = link.attr("href")?;
        let Ok(id) = article_id(&href) else { continue };
        if !seen.insert(id.to_string()) {
            continue;
        }
        let image = card
            .one("img.figure[src]")
            .and_then(|x| x.attr("src").ok())
            .and_then(|x| picture(&x).ok());
        let mut row = item(
            &format!("ig:{id}"),
            &title,
            image.as_ref().map_or("", Url::as_str),
        );
        row["url"] = json!(format!("{BASE}{href}"));
        row["status"] = json!("completed");
        items.push(row);
    }
    Ok((items, doc.one(".paging-next a[href]").is_some()))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let category = if search {
        port_support::filter(args, "category", &CATEGORIES)?
    } else {
        match args["listingId"].as_str() {
            None | Some("latest") => "",
            Some(category @ ("event" | "tokushu")) => category,
            _ => return Err("invalid_request"),
        }
    };
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    if query.is_empty() {
        let (rows, next) = archive(page, category)?;
        return Ok(list_out(rows, next.then_some(page + 1)));
    }
    // The HTML archive exposes pagination while site search depends on a
    // separate UI. Search the five newest pages of the chosen archive.
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for n in 1..=5 {
        let (rows, next) = archive(n, category)?;
        items.extend(rows.into_iter().filter(|row| {
            row["title"]
                .as_str()
                .is_some_and(|s| s.to_lowercase().contains(&query))
                && row["id"]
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

fn article(prefix: &str, id: &str) -> Result<(String, Node, String, usize)> {
    let url = article_url(prefix, id)?;
    let doc = Node::parse(&http(&url)?)?;
    let title = doc.require("h1.head")?.text()?;
    let count = photo_count(&title).ok_or("not_found")?;
    if doc.one("a[href='/category/cosplay/']").is_none() && !title.starts_with("【コスプレ】")
    {
        return Err("not_found");
    }
    Ok((url, doc, title, count))
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|x| x.attr("content").ok())
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title, _) = article("ig:", id)?;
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

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (url, _, title, count) = article("ig:", id)?;
    let item = id.strip_prefix("ig:").ok_or("invalid_request")?;
    Ok(alloc::vec![C {
        id: format!("ig-gallery:{item}"),
        title,
        url,
        order: 0,
        count: Some(count)
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, doc, _, count) = article("ig-gallery:", id)?;
    let item = id.strip_prefix("ig-gallery:").ok_or("invalid_request")?;
    let prefix = format!("/article/img/{item}/");
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    // Both the quick gallery and full gallery repeat the first eight
    // thumbnails. Image-viewer HTML uses /imgs/zoom/{id}.jpg directly.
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
        let url = format!("{BASE}/imgs/zoom/{photo}.jpg");
        pages.push(page_value(id, photo, pages.len(), &url));
    }
    if pages.len() != count {
        return Err("chapter_unavailable");
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
