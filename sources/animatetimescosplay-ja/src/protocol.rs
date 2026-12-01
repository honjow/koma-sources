const ARCHIVE: &str = "https://www.animatetimes.com/cosplay/";

fn numeric_id(id: &str) -> Result<&str> {
    if (1..=15).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) {
        Ok(id)
    } else {
        Err("invalid_request")
    }
}

fn address_id(value: &str, path: &str) -> Result<(Url, String)> {
    let url = port_support::absolute(BASE, value)?;
    if url.scheme() != "https"
        || url.host_str() != Some("www.animatetimes.com")
        || url.path() != path
    {
        return Err("invalid_request");
    }
    let id = url
        .query_pairs()
        .find(|(k, _)| k == "id")
        .ok_or("invalid_request")?
        .1
        .into_owned();
    numeric_id(&id)?;
    Ok((url, id))
}

fn allowed_image_host(host: &str) -> bool {
    matches!(
        host,
        "img.animatetimes.com" | "img1.animatetimes.com" | "img2.animatetimes.com"
    )
}

fn picture(value: &str) -> Result<Url> {
    let url = image_url(value)?;
    let path = url.path().as_bytes();
    if url.fragment().is_some()
        || !matches!(path, [b'/', a, b, c, d, b'/', _, _, b'/', ..] if [a,b,c,d].iter().all(|x| x.is_ascii_digit()))
        || !is_picture(&url)
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "archive", "listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let original = label(r, "filter.original")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "order",
            &label(r, "filter.order")?,
            "search",
            &[("", &original), ("reverse", &reverse)]
        )],
    ))
}

fn archive(page: usize) -> Result<(Vec<Value>, bool)> {
    let doc = Node::parse(&http(&format!("{ARCHIVE}?p={page}"))?)?;
    let section = doc.require(".l-content-main .l-box--article")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for a in section.all(".c-headline-list a.c-headline-link[href*='/news/details.php']")? {
        let (url, id) = address_id(&a.attr("href")?, "/news/details.php")?;
        let Some(img) = a.one(".c-headline-img img[src][alt]") else {
            continue;
        };
        let title = img.attr("alt")?;
        if title.trim().is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let cover = picture(&img.attr("src")?).ok();
        let mut m = item(
            &format!("atcos:{id}"),
            &title,
            cover.as_ref().map_or("", Url::as_str),
        );
        m["url"] = json!(url.as_str());
        items.push(m);
    }
    let next = section.one(".c-pagination__side--next").is_some();
    Ok((items, next))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    let order = if search {
        port_support::filter(args, "order", &[("", ""), ("reverse", "")])?
    } else {
        ""
    };
    if query.is_empty() && order.is_empty() {
        let (items, next) = archive(page)?;
        return Ok(list_out(items, next.then_some(page + 1)));
    }
    if query.len() > 256 {
        return Err("invalid_request");
    }
    // The site's keyword page delegates to Google CSE. Use the five newest
    // first-party cosplay archive pages only, preserving the section boundary.
    const SEARCH_PAGES: usize = 5;
    const PAGE_SIZE: usize = 28;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for n in 1..=SEARCH_PAGES {
        let (rows, has_next) = archive(n)?;
        items.extend(rows.into_iter().filter(|m| {
            m["title"]
                .as_str()
                .is_some_and(|title| title.to_lowercase().contains(&query))
                && m["id"]
                    .as_str()
                    .is_some_and(|id| seen.insert(id.to_string()))
        }));
        if !has_next {
            break;
        }
    }
    if order == "reverse" {
        items.reverse();
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (items.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        items.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn article(id: &str) -> Result<(String, Node)> {
    let url = format!("{BASE}/news/details.php?id={}", numeric_id(id)?);
    let doc = Node::parse(&http(&url)?)?;
    // The host may call a known numeric article ID directly. Keep this source
    // within the editor's cosplay tag even on those direct requests.
    let is_cosplay = doc
        .all(".l-content-main a.c-taglist-link")?
        .iter()
        .any(|tag| {
            tag.attr("href")
                .ok()
                .and_then(|u| address_id(&u, "/tag/details.php").ok())
                .is_some_and(|(_, id)| id == "1395")
        });
    if !is_cosplay {
        return Err("not_found");
    }
    Ok((url, doc))
}

fn headline(doc: &Node) -> Result<String> {
    doc.require(".l-content-main h1.c-heading-article")?.text()
}

fn metadata(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|x| x.attr("content").ok())
}

fn details(v: &Value) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let (url, doc) = article(mid.strip_prefix("atcos:").ok_or("invalid_request")?)?;
    let cover = metadata(&doc, "image").and_then(|n| picture(&n).ok());
    let mut out = item(
        mid,
        &headline(&doc)?,
        cover.as_ref().map_or("", Url::as_str),
    );
    out["url"] = json!(url);
    out["description"] = json!(metadata(&doc, "description").unwrap_or_default());
    out["status"] = json!("completed");
    out["tags"] = json!(["コスプレ"]);
    Ok(out)
}

fn gallery(id: &str, doc: &Node) -> Result<Vec<((usize, usize), Url)>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    // This side panel uses the same photo src as the article body and carries
    // the original article-page/photo numbers for the complete image gallery.
    for a in doc.all(".l-content-main .l-box--article a.c-item-link[href*='/news/img.php']")? {
        let (url, article_id) = address_id(&a.attr("href")?, "/news/img.php")?;
        if article_id != id {
            continue;
        }
        let mut page = None;
        let mut number = None;
        for (k, v) in url.query_pairs() {
            match k.as_ref() {
                "p" => page = v.parse::<usize>().ok(),
                "n" => number = v.parse::<usize>().ok(),
                _ => {}
            }
        }
        let (Some(page), Some(number)) = (page, number) else {
            continue;
        };
        if page == 0 || number == 0 || !seen.insert((page, number)) {
            continue;
        }
        let img = picture(&a.require("img[src]")?.attr("src")?)?;
        rows.push(((page, number), img));
    }
    rows.sort_by_key(|r| r.0);
    Ok(rows)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?
        .strip_prefix("atcos:")
        .ok_or("invalid_request")?;
    let (url, doc) = article(id)?;
    let pages = gallery(id, &doc)?;
    if pages.is_empty() {
        return Ok(Vec::new());
    }
    Ok(alloc::vec![C {
        id: format!("atcos-gallery:{id}"),
        title: headline(&doc)?,
        url,
        order: 0,
        count: Some(pages.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix("atcos-gallery:")
        .ok_or("invalid_request")?;
    let (_, doc) = article(id)?;
    Ok(gallery(id, &doc)?
        .into_iter()
        .enumerate()
        .map(|(index, ((p, n), image))| {
            page_value(chapter, &format!("{p}-{n}"), index, image.as_str())
        })
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
