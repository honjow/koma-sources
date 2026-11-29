const HOST: &str = "www.gunnerkrigg.com";
const ARCHIVE: &str = "https://www.gunnerkrigg.com/archives/";
const WORK: &str = "gkc:archives";
const COVER: &str = "https://www.gunnerkrigg.com/comics/00000001.jpg";
const AUTHORS: &[&str] = &["Tom Siddell"];
const TAGS: &[&str] = &["Science fantasy", "Boarding school", "Mythology"];
const READER_IMAGE: &str = "img.comic_image[src]";
const IMAGE_PREFIXES: &[&str] = &["/comics/"];
fn valid_page(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 8
        && s.bytes().all(|b| b.is_ascii_digit())
        && s.parse::<u32>().is_ok_and(|n| n > 0)
}
fn is_reader(url: &Url) -> bool {
    url.path() == "/"
        && url
            .query()
            .and_then(|q| q.strip_prefix("p="))
            .is_some_and(valid_page)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    if args_id(v, "mangaId")? != WORK {
        return Err("invalid_request");
    }
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for a in doc.all(".chapters a.chapter_button[href]")? {
        let href = a.attr("href")?;
        let Some(key) = href
            .split_once("?p=")
            .map(|(_, p)| p)
            .filter(|p| valid_page(p))
        else {
            continue;
        };
        if !seen.insert(key.to_string()) {
            continue;
        }
        let title = a.text()?;
        rows.push(C {
            id: format!("gkc-ch:{key}"),
            title,
            url: format!("{BASE}/?p={key}"),
            order: rows.len(),
            locked: false,
        });
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    chapter_rows(v, rows)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let key = chapter
        .strip_prefix("gkc-ch:")
        .filter(|p| valid_page(p))
        .ok_or("invalid_request")?;
    let doc = document(ARCHIVE)?;
    // The official select identifies real pages and includes deliberate numeric gaps.
    let selector = format!(".chapters a.chapter_button[href$='?p={key}'] + select option[value]");
    let mut rows = vec![];
    for node in doc.all(&selector)? {
        let key = node.attr("value")?;
        if valid_page(&key) {
            rows.push(page_value(
                chapter,
                rows.len(),
                &format!("{BASE}/?p={key}#koma-page"),
            ));
        }
    }
    Ok(rows)
}
fn allowed_image_host(host: &str) -> bool {
    host == HOST
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"status","type":"select","scope":"search",
        "name":label(r,"filter.status")?,"default":"",
        "options":[{"value":"","label":label(r,"filter.all")?},
            {"value":"ongoing","label":label(r,"status.ongoing")?},
            {"value":"completed","label":label(r,"status.completed")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        result["useSearchForFilters"] = json!(true);
    }
    Ok(result)
}
fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["authors"] = json!(AUTHORS);
    row["description"] = json!(DESCRIPTION);
    row["status"] = json!("ongoing");
    row["tags"] = json!(TAGS);
    row["url"] = json!(ARCHIVE);
    row
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let (query, status) = if search {
        (
            v["args"]["query"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_lowercase(),
            v["args"]["filters"]["status"].as_str().unwrap_or(""),
        )
    } else {
        ("".into(), "")
    };
    if query.len() > 256 || !["", "ongoing", "completed"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && status != "completed"
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || DESCRIPTION.to_lowercase().contains(&query));
    Ok(list_out(if matches { vec![work()] } else { vec![] }, None))
}
fn details(v: &Value) -> Result<Value> {
    if args_id(v, "mangaId")? != WORK {
        return Err("invalid_request");
    }
    Ok(work())
}
fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    let page = pg(v)?;
    let start = (page - 1) * 100;
    let next = (start + 100 < rows.len()).then_some(page + 1);
    Ok((rows.into_iter().skip(start).take(100).collect(), next))
}
fn direct_image(url: &Url) -> bool {
    url.fragment().is_none()
        && IMAGE_PREFIXES.iter().any(|p| url.path().starts_with(p))
        && matches!(
            url.path().rsplit('.').next(),
            Some("png" | "jpg" | "jpeg" | "webp" | "gif")
        )
}
fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") && is_reader(&url) {
        url.set_fragment(None);
        let doc = document(url.as_str())?;
        let src = doc.require(READER_IMAGE)?.attr("src")?;
        url = image_url(port_support::absolute(BASE, &src)?.as_str())?;
    }
    if !direct_image(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
