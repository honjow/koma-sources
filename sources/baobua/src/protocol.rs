const CATEGORY: [(&str, &str); 7] = [
    ("", "filter.all"),
    ("Xiuren", "listing.xiuren"),
    ("hot%20girl", "listing.hot_girl"),
    ("Chinese", "listing.chinese"),
    ("Asia", "listing.asia"),
    ("Cosplay", "listing.cosplay"),
    ("Couple", "listing.couple"),
];

const LISTINGS: [(&str, &str); 7] = [
    ("latest", "listing.latest"),
    ("xiuren", "listing.xiuren"),
    ("hot_girl", "listing.hot_girl"),
    ("chinese", "listing.chinese"),
    ("asia", "listing.asia"),
    ("cosplay", "listing.cosplay"),
    ("couple", "listing.couple"),
];
const GALLERY_SELECTOR: &str = "div.contentme a[href^='/img.html'] img[src]";

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "go.thismore.fun" | "blogger.googleusercontent.com")
}

fn picture(raw: &str) -> Result<Url> {
    let url = port_support::absolute(BASE, raw)?;
    let url = if matches!(
        url.host_str(),
        Some("i0.wp.com" | "i1.wp.com" | "i2.wp.com" | "i3.wp.com")
    ) {
        image_url(&format!("https://{}", url.path().trim_start_matches('/')))?
    } else {
        image_url(url.as_str())?
    };
    let ok = match url.host_str() {
        Some("go.thismore.fun") => is_picture(&url),
        Some("blogger.googleusercontent.com") => url.path().starts_with("/img/"),
        _ => false,
    };
    if !ok || url.fragment().is_some() {
        return Err("invalid_request");
    }
    Ok(url)
}

fn token(path: &str) -> Result<&str> {
    let id = path
        .strip_prefix("/spot/")
        .and_then(|s| s.strip_suffix(".html"))
        .ok_or("invalid_request")?;
    if !(1..=250).contains(&id.len())
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'_' | b'-' | b'='))
    {
        return Err("invalid_request");
    }
    Ok(id)
}

fn gallery_url(id: &str, prefix: &str) -> Result<Url> {
    let suffix = id.strip_prefix(prefix).ok_or("invalid_request")?;
    let path = format!("/spot/{suffix}.html");
    token(&path)?;
    port_support::absolute(BASE, &path)
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut out = Vec::with_capacity(LISTINGS.len());
    for (id, key) in LISTINGS {
        out.push(listing(r, id, key)?);
    }
    Ok(json!({ "listings": out }))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut opts: Vec<(&str, String)> = Vec::with_capacity(CATEGORY.len());
    for &(value, key) in &CATEGORY {
        opts.push((value, label(r, key)?));
    }
    let refs: Vec<(&str, &str)> = opts.iter().map(|(v, l)| (*v, l.as_str())).collect();
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "category",
            &label(r, "filter.category")?,
            "search",
            &refs
        )],
    ))
}

fn archive(page: usize, query: &str, category: &str) -> Result<(Vec<Value>, bool)> {
    let path = if !category.is_empty() {
        format!("/category/{category}")
    } else if !query.is_empty() {
        "/search".into()
    } else {
        "/".into()
    };
    let mut url = port_support::absolute(BASE, &path)?;
    if category.is_empty() && !query.is_empty() {
        url.query_pairs_mut().append_pair("q", query);
    }
    url.query_pairs_mut().append_pair("page", &page.to_string());
    let doc = Node::parse(&http(url.as_str())?)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(".thcovering-video")? {
        let Some(link) = card.one("a.denomination[href]") else {
            continue;
        };
        let url = port_support::absolute(BASE, &link.attr("href")?)?;
        if url.host_str() != Some("baobua.net") {
            continue;
        }
        let Ok(id) = token(url.path()) else { continue };
        let title = link.text()?;
        if title.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        let image = card
            .one("img.xld[src]")
            .and_then(|x| x.attr("src").ok())
            .and_then(|x| picture(&x).ok());
        let mut row = item(
            &format!("bao:{id}"),
            &title,
            image.as_ref().map_or("", Url::as_str),
        );
        row["url"] = json!(url.as_str());
        row["status"] = json!("completed");
        rows.push(row);
    }
    Ok((rows, doc.one("a.page-numbers.next").is_some()))
}

fn listing_category(id: Option<&str>) -> Result<&'static str> {
    match id {
        None | Some("" | "latest" | "popular") => Ok(""),
        Some("xiuren") => Ok("Xiuren"),
        Some("hot_girl") => Ok("hot%20girl"),
        Some("chinese") => Ok("Chinese"),
        Some("asia") => Ok("Asia"),
        Some("cosplay") => Ok("Cosplay"),
        Some("couple") => Ok("Couple"),
        Some(_) => Err("invalid_request"),
    }
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let category = if search {
        port_support::filter(args, "category", &CATEGORY)?
    } else {
        listing_category(args["listingId"].as_str())?
    };
    let query = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    if !category.is_empty() && !query.is_empty() {
        // The native search route does not accept a category. Intersect
        // titles inside the first three category pages and terminate locally.
        let query = query.to_lowercase();
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for n in 1..=3 {
            let (rows, next) = archive(n, "", category)?;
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
        let start = (page - 1) * 24;
        let next = (items.len() > start + 24).then_some(page + 1);
        return Ok(list_out(
            items.into_iter().skip(start).take(24).collect(),
            next,
        ));
    }
    let (rows, next) = archive(page, query, category)?;
    Ok(list_out(rows, next.then_some(page + 1)))
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|x| x.attr("content").ok())
}

fn gallery(url: &Url) -> Result<Node> {
    let doc = Node::parse(&http(url.as_str())?)?;
    if doc.one(GALLERY_SELECTOR).is_none() {
        return Err("chapter_unavailable");
    }
    Ok(doc)
}

fn headline(doc: &Node) -> Result<String> {
    let title = meta(doc, "title").ok_or("parse_error")?;
    Ok(title
        .strip_prefix("BaoBua.Net: ")
        .unwrap_or(&title)
        .to_string())
}

fn details(v: &Value) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let url = gallery_url(mid, "bao:")?;
    let doc = gallery(&url)?;
    let cover = meta(&doc, "image")
        .and_then(|x| picture(&x).ok())
        .or_else(|| {
            doc.one(GALLERY_SELECTOR)
                .and_then(|x| x.attr("src").ok())
                .and_then(|x| picture(&x).ok())
        });
    let mut row = item(
        mid,
        &headline(&doc)?,
        cover.as_ref().map_or("", Url::as_str),
    );
    let tags: Vec<_> = doc
        .all(".it-categories a")?
        .into_iter()
        .filter_map(|x| x.text().ok())
        .filter(|x| !x.is_empty())
        .collect();
    row["tags"] = json!(tags);
    row["url"] = json!(url.as_str());
    row["status"] = json!("completed");
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let mid = args_id(v, "mangaId")?;
    let url = gallery_url(mid, "bao:")?;
    let doc = gallery(&url)?;
    Ok(alloc::vec![C {
        id: format!("bao-gallery:{}", token(url.path())?),
        title: headline(&doc)?,
        url: url.into(),
        order: 0,
        count: None,
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let mut url = gallery_url(id, "bao-gallery:")?;
    let path = url.path().to_string();
    let mut pages = Vec::new();
    let mut visited = BTreeSet::new();
    let mut images = BTreeSet::new();
    for _ in 0..60 {
        if !visited.insert(url.to_string()) {
            return Err("parse_error");
        }
        let doc = gallery(&url)?;
        for img in doc.all(GALLERY_SELECTOR)? {
            let u = picture(&img.attr("src")?)?;
            if images.insert(u.to_string()) {
                pages.push(page_value(
                    id,
                    &pages.len().to_string(),
                    pages.len(),
                    u.as_str(),
                ));
            }
        }
        let Some(next) = doc.one("a.page-numbers.next") else {
            return Ok(pages);
        };
        let next = port_support::absolute(BASE, &next.attr("href")?)?;
        if next.scheme() != "https"
            || next.host_str() != Some("baobua.net")
            || next.port().is_some()
            || next.fragment().is_some()
            || next.path() != path
        {
            return Err("parse_error");
        }
        url = next;
    }
    Err("result_too_large")
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
