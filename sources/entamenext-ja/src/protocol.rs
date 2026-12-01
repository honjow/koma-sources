const CHANNELS: [(&str, &str, usize); 6] = [
    ("latest", "/articles/lists", 10),
    ("popular", "/most_viewed/lists", 10),
    ("features", "/category/lists/feature_interview", 8),
    ("news", "/category/lists/news", 8),
    ("columns", "/category/lists/column", 8),
    ("comics", "/category/lists/comic", 8),
];

fn allowed_image_host(host: &str) -> bool {
    host == "images.entamenext.com"
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(raw)?;
    if !(url.path().starts_with("/articles/") || url.path().starts_with("/articles_photos/"))
        || url.fragment().is_some()
        || !is_picture(&url)
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn background(style: &str) -> Option<&str> {
    let (_, tail) = style.split_once("url(")?;
    Some(tail.split_once(')')?.0.trim_matches([' ', '\'', '"']))
}

fn numeric(id: &str) -> Result<&str> {
    if (1..=12).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) {
        Ok(id)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut rows = Vec::new();
    for (id, _, _) in CHANNELS {
        rows.push(listing(r, id, &format!("listing.{id}"))?);
    }
    Ok(json!({"listings":rows}))
}

fn filters(_r: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn cards(doc: &Node, selector: &str) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for node in doc.all(selector)? {
        let href = node.attr("href")?;
        let Ok(url) = port_support::absolute(BASE, &href) else {
            continue;
        };
        if url.scheme() != "https" || url.host_str() != Some("entamenext.com") {
            continue;
        }
        let Some(id) = url
            .path()
            .strip_prefix("/articles/detail/")
            .and_then(|s| numeric(s).ok())
        else {
            continue;
        };
        let Some(title) = node
            .one(".tit")
            .and_then(|n| n.text().ok())
            .filter(|t| !t.is_empty())
        else {
            continue;
        };
        let Some(url) = node
            .one(".img[style], .ent_img-box[style]")
            .and_then(|n| n.attr("style").ok())
            .and_then(|s| background(&s).and_then(|raw| picture(raw).ok()))
        else {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        }
        let mut row = item(&format!("ent:{id}"), &title, url.as_str());
        row["url"] = json!(format!("{BASE}/articles/detail/{id}"));
        row["status"] = json!("completed");
        rows.push(row);
    }
    Ok(rows)
}

fn archive(id: &str, page: usize) -> Result<(Vec<Value>, bool)> {
    let (_, path, width) = CHANNELS
        .iter()
        .find(|(key, _, _)| *key == id)
        .ok_or("invalid_request")?;
    let url = if page == 1 {
        format!("{BASE}{path}")
    } else {
        format!("{BASE}{path}/{}", (page - 1) * width)
    };
    let body = match http(&url) {
        Err("not_found") if page > 1 => return Ok((Vec::new(), false)),
        response => response?,
    };
    let doc = Node::parse(&body)?;
    let next = format!("{path}/{}", page * width);
    let rows = cards(&doc, ".contLeft .articlesList a[href*='/articles/detail/']")?;
    let more = doc.all("a[href]")?.iter().any(|n| {
        n.attr("href")
            .ok()
            .and_then(|s| port_support::absolute(BASE, &s).ok())
            .is_some_and(|u| u.host_str() == Some("entamenext.com") && u.path() == next)
    });
    Ok((rows, more))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    if query.is_empty() {
        let id = if search {
            "latest"
        } else {
            args["listingId"].as_str().unwrap_or("latest")
        };
        let (rows, more) = archive(id, page)?;
        return Ok(list_out(rows, more.then_some(page + 1)));
    }
    // The direct web search is a browser form with a private CSRF session.
    // Search this title snapshot using only public editorial GETs.
    let doc = Node::parse(&http(&format!("{BASE}/"))?)?;
    let mut matches = cards(&doc, ".ent_slide-top a[href*='/articles/detail/']")?;
    for p in 1..=5 {
        let (rows, more) = archive("latest", p)?;
        matches.extend(rows);
        if !more {
            break;
        }
    }
    let mut seen = BTreeSet::new();
    matches.retain(|row| {
        row["title"]
            .as_str()
            .is_some_and(|s| s.to_lowercase().contains(&query))
            && row["id"]
                .as_str()
                .is_some_and(|id| seen.insert(id.to_string()))
    });
    let start = (page - 1) * 10;
    let next = (matches.len() > start + 10).then_some(page + 1);
    Ok(list_out(
        matches.into_iter().skip(start).take(10).collect(),
        next,
    ))
}

fn home(r: &[u8]) -> Result<Value> {
    let doc = Node::parse(&http(&format!("{BASE}/"))?)?;
    let mut sections = Vec::new();
    for (id, selector) in [
        ("features", ".ent_slide-top a[href*='/articles/detail/']"),
        ("popular", ".ent_ranking-sec a[href*='/articles/detail/']"),
        ("news", ".ent_feature-sec a[href*='/articles/detail/']"),
        ("columns", ".ent_column-sec a[href*='/articles/detail/']"),
    ] {
        let rows = cards(&doc, selector)?;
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
    let key = numeric(id.strip_prefix(prefix).ok_or("invalid_request")?)?;
    let url = format!("{BASE}/articles/detail/{key}");
    let doc = Node::parse(&http(&url)?)?;
    let title = doc.require("h1.tit")?.text()?;
    Ok((url, doc, title))
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|n| n.attr("content").ok())
}

fn lead(doc: &Node, key: &str) -> Option<Url> {
    let selector = format!(".contLeft img[src*='/{key}/']");
    doc.one(&selector)
        .and_then(|n| n.attr("src").ok())
        .and_then(|s| picture(&s).ok())
        .or_else(|| meta(doc, "image").and_then(|s| picture(&s).ok()))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("ent:", id)?;
    let cover = lead(&doc, id.strip_prefix("ent:").ok_or("invalid_request")?);
    let mut row = item(id, &title, cover.as_ref().map_or("", Url::as_str));
    row["url"] = json!(url);
    row["status"] = json!("completed");
    if let Some(desc) = meta(&doc, "description") {
        row["description"] = json!(desc);
    }
    Ok(row)
}

fn gallery_url(doc: &Node, key: &str) -> Option<String> {
    let selector = format!("a[href*='/articles/gallery/{key}/1']");
    let link = doc.one(&selector)?.attr("href").ok()?;
    let url = port_support::absolute(BASE, &link).ok()?;
    if url.scheme() == "https"
        && url.host_str() == Some("entamenext.com")
        && url.path() == format!("/articles/gallery/{key}/1")
    {
        Some(url.into())
    } else {
        None
    }
}

fn photos(doc: &Node, key: &str) -> Result<Vec<Url>> {
    let Some(url) = gallery_url(doc, key) else {
        return Ok(lead(doc, key).into_iter().collect());
    };
    let gallery = Node::parse(&http(&url)?)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for img in gallery.all(".articleGalleryList p.img[style]")? {
        let style = img.attr("style")?;
        let Some(raw) = background(&style) else {
            continue;
        };
        let mut url = picture(raw)?;
        let path: Vec<_> = url.path_segments().ok_or("parse_error")?.collect();
        if path.len() != 5 || path[0] != "articles_photos" || path[2] != key {
            continue;
        }
        // The publisher's ORG rendition uses the same file key as the thumbnails.
        let path = format!("/{}/{}/{}/ORG/{}", path[0], path[1], path[2], path[4]);
        url.set_path(&path);
        if seen.insert(url.to_string()) {
            rows.push(url);
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (url, doc, title) = article("ent:", id)?;
    let key = id.strip_prefix("ent:").ok_or("invalid_request")?;
    let count = if gallery_url(&doc, key).is_some() {
        None
    } else if lead(&doc, key).is_some() {
        Some(1)
    } else {
        return Ok(Vec::new());
    };
    Ok(alloc::vec![C {
        id: format!("ent-gallery:{key}"),
        title,
        url,
        order: 0,
        count
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, doc, _) = article("ent-gallery:", id)?;
    let key = id.strip_prefix("ent-gallery:").ok_or("invalid_request")?;
    Ok(photos(&doc, key)?
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
