const WORK: &str = "cosplaymode:snap:";
const CHAPTER: &str = "cosplaymode:gallery:";
const ARCHIVE: &str = "https://cosplaymode.net/category/snap/";
const UPLOADS: &str = "/wp-content/uploads/";
const YEARS: &[&str] = &["2023", "2022"];

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut options = vec![json!({"value":"","label":label(r,"filter.all")?})];
    options.extend(YEARS.iter().map(|y| json!({"value":y,"label":y})));
    Ok(search_filters(
        r,
        vec![
            json!({"type":"select","id":"year","name":label(r,"filter.year")?,"scope":"search","default":"","options":options}),
        ],
    ))
}

fn picture(raw: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.fragment().is_none() && u.path().starts_with(UPLOADS) && is_picture(&u)).then_some(u)
}

fn thumb(node: &Node, selector: &str) -> Option<Url> {
    picture(&attr(node, selector, "data-src")).or_else(|| picture(&attr(node, selector, "src")))
}

fn entry_id(url: &str) -> Option<u64> {
    let u = port_support::absolute(BASE, url).ok()?;
    if u.origin().ascii_serialization() != BASE {
        return None;
    }
    positive(u.path().strip_prefix("/snap/")?.trim_end_matches('/'))
}

fn card(node: &Node, year: &str) -> Option<Value> {
    let url = node.attr("href").ok()?;
    let id = entry_id(&url)?;
    let title = text(node, ".p-postList__title");
    let published = attr(node, "time[datetime]", "datetime");
    if title.is_empty() || (!year.is_empty() && !published.starts_with(year)) {
        return None;
    }
    let cover = thumb(node, "img.c-postThumb__img");
    let mut item = item(
        &format!("{WORK}{id}"),
        &title,
        cover.as_ref().map_or("", Url::as_str),
    );
    item["status"] = json!("completed");
    item["url"] = json!(url);
    Some(item)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    if !search && !matches!(args["listingId"].as_str(), Some("archive") | None) {
        return Err("invalid_request");
    }
    let year = if search {
        args["filters"]["year"].as_str().unwrap_or("")
    } else {
        ""
    };
    if !year.is_empty() && !YEARS.contains(&year) {
        return Err("invalid_request");
    }
    let q = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let url = if q.is_empty() && year.is_empty() {
        if page == 1 {
            ARCHIVE.to_string()
        } else {
            format!("{ARCHIVE}page/{page}/")
        }
    } else {
        let mut url = Url::parse(BASE).map_err(|_| "internal_error")?;
        if page > 1 {
            url.set_path(&format!("/page/{page}/"));
        }
        let mut pairs = url.query_pairs_mut();
        // The event-snap category is 8. Explicit s="" keeps the site's
        // filtered search route active for the year-only result.
        pairs.append_pair("cat", "8").append_pair("s", q);
        if !year.is_empty() {
            pairs.append_pair("year", year);
        }
        drop(pairs);
        url.to_string()
    };
    let document = Node::parse(&http(&url)?)?;
    let mut seen = BTreeSet::new();
    let items = document
        .all("a.p-postList__link")?
        .into_iter()
        .filter_map(|node| card(&node, year))
        .filter(|item| {
            item["id"]
                .as_str()
                .is_some_and(|id| seen.insert(id.to_string()))
        })
        .collect::<Vec<_>>();
    let next = document.one("a.page-numbers.-to-next").map(|_| page + 1);
    Ok(list_out(items, next))
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn work_url(id: u64) -> String {
    format!("{BASE}/snap/{id}/")
}

fn document(id: u64) -> Result<Node> {
    let doc = Node::parse(&http(&work_url(id))?)?;
    if entry_id(&attr(&doc, "link[rel='canonical']", "href")) != Some(id) {
        return Err("not_found");
    }
    Ok(doc)
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let doc = document(id)?;
    let title = doc.require("h1.c-postTitle__ttl")?.text()?;
    let cover = picture(&attr(&doc, "meta[property='og:image']", "content"));
    let mut work = item(
        &format!("{WORK}{id}"),
        &title,
        cover.as_ref().map_or("", Url::as_str),
    );
    let desc = attr(&doc, "meta[property='og:description']", "content");
    if !desc.trim().is_empty() {
        work["description"] = json!(desc);
    }
    work["status"] = json!("completed");
    work["url"] = json!(work_url(id));
    work["tags"] = json!(["イベントスナップ"]);
    Ok(work)
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".post_content img")?
        .into_iter()
        .filter(|img| {
            // Related-article cards are rendered inside the article body.
            !img.attr("class")
                .unwrap_or_default()
                .split_ascii_whitespace()
                .any(|class| class == "c-postThumb__img")
        })
        .filter_map(|img| {
            picture(&img.attr("data-src").unwrap_or_default())
                .or_else(|| picture(&img.attr("src").unwrap_or_default()))
        })
        .filter(|u| seen.insert(u.path().to_string()))
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work_id(v)?;
    let doc = document(id)?;
    let title = doc.require("h1.c-postTitle__ttl")?.text()?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{id}"),
        url: work_url(id),
        title,
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    Ok(photos(&document(id)?)?
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, u.path(), i, u.as_str()))
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    host == "cosplaymode.net"
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
