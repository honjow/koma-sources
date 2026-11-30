const HOST: &str = "www.exocomics.com";
const ARCHIVE: &str = "https://www.exocomics.com/archive/";
const WORK_PREFIX: &str = "exo:";
const CHAPTER_PREFIX: &str = "exo-ch:";
const PAGE_SIZE: usize = 18;

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn number(id: &str) -> bool {
    !id.is_empty() && id.len() <= 8 && id.bytes().all(|b| b.is_ascii_digit())
}

fn article(id: &str) -> String {
    format!("{BASE}/{id}/")
}

fn picture(src: &str) -> Option<Url> {
    let absolute = port_support::absolute(BASE, src).ok()?;
    let url = image_url(absolute.as_str()).ok()?;
    let (series, file) = url.path().strip_prefix('/')?.split_once('/')?;
    let ext = file.rsplit_once('.')?.1;
    (url.fragment().is_none()
        && number(series)
        && valid_slug(file)
        && ["jpeg", "jpg", "png", "gif", "webp"]
            .iter()
            .any(|e| ext.eq_ignore_ascii_case(e)))
    .then_some(url)
}

fn comic(id: &str, caption: &str, image: &str) -> Value {
    let mut row = item(&format!("{WORK_PREFIX}{id}"), &format!("#{id}"), image);
    row["description"] = json!(caption);
    row["authors"] = json!(["Li Chen"]);
    row["tags"] = json!(["Humor", "Comic strip"]);
    row["url"] = json!(article(id));
    row["status"] = json!("completed");
    row
}

fn index() -> Result<Vec<Value>> {
    let doc = document(ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for card in doc.all(".archive > a[href]")? {
        let Ok(href) = card.attr("href") else {
            continue;
        };
        let Ok(url) = port_support::absolute(ARCHIVE, &href) else {
            continue;
        };
        let id = url.path().trim_matches('/');
        if url.host_str() != Some(HOST) || !number(id) || !seen.insert(id.to_string()) {
            continue;
        }
        let caption = card.attr("title").unwrap_or_default();
        let thumb = card
            .one("picture img[src]")
            .and_then(|img| img.attr("src").ok())
            .and_then(|src| picture(&src));
        rows.push(comic(
            id,
            caption.trim(),
            thumb.as_ref().map_or("", Url::as_str),
        ));
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},
        {"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut value = json!({"filters":[{"id":"order","scope":"search","type":"select",
        "name":label(r,"filter.order")?,"default":"newest",
        "options":[{"value":"newest","label":label(r,"sort.newest")?},
            {"value":"oldest","label":label(r,"sort.oldest")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        value["useSearchForFilters"] = json!(true);
    }
    Ok(value)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let (query, order) = if search {
        (
            args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            args["filters"]["order"].as_str().unwrap_or("newest"),
        )
    } else {
        (
            String::new(),
            match args["listingId"].as_str().unwrap_or("latest") {
                "latest" => "newest",
                "archive" => "oldest",
                _ => return Err("invalid_request"),
            },
        )
    };
    if query.len() > 256 || !["oldest", "newest"].contains(&order) {
        return Err("invalid_request");
    }
    let page = pg(v)?;
    let mut rows = index()?;
    if !query.is_empty() {
        rows.retain(|row| {
            ["title", "description"].iter().any(|key| {
                row[key]
                    .as_str()
                    .is_some_and(|s| s.to_lowercase().contains(&query))
            })
        });
    }
    if order == "oldest" {
        rows.reverse();
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (start + PAGE_SIZE < rows.len()).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn id_key<'a>(v: &'a Value, field: &str, prefix: &str) -> Result<&'a str> {
    args_id(v, field)?
        .strip_prefix(prefix)
        .filter(|s| number(s))
        .ok_or("invalid_request")
}

fn original_images(doc: &Node) -> Result<Vec<(Url, String)>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for img in doc.all("#main-comic img[src]")? {
        let Some(url) = img.attr("src").ok().and_then(|s| picture(&s)) else {
            continue;
        };
        if seen.insert(url.to_string()) {
            out.push((url, img.attr("title").unwrap_or_default()));
        }
    }
    Ok(out)
}

fn details(v: &Value) -> Result<Value> {
    let id = id_key(v, "mangaId", WORK_PREFIX)?;
    let images = original_images(&document(&article(id))?)?;
    let (image, caption) = images.first().ok_or("not_found")?;
    Ok(comic(id, caption.trim(), image.as_str()))
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let id = id_key(v, "mangaId", WORK_PREFIX)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let url = article(id);
    if original_images(&document(&url)?)?.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok((
        vec![C {
            id: format!("{CHAPTER_PREFIX}{id}"),
            title: format!("#{id}"),
            url,
            order: 0,
            locked: false,
        }],
        None,
    ))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = id_key(v, "chapterId", CHAPTER_PREFIX)?;
    let chapter = args_id(v, "chapterId")?;
    Ok(original_images(&document(&article(id))?)?
        .iter()
        .enumerate()
        .map(|(i, (url, _))| page_value(chapter, i, url.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
