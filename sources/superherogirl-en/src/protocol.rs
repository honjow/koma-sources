const WORK: &str = "shg:main";
const AUTHOR: &str = "Faith Erin Hicks";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Superheroes", "Comedy"];

fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["url"] = json!(ARCHIVE);
    row["authors"] = json!([AUTHOR]);
    row["status"] = json!(STATUS);
    row["tags"] = json!(TAGS);
    row["description"] = json!(DESCRIPTION);
    row
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"status","type":"select","scope":"search",
        "name":label(r,"filter.status")?,"default":"",
        "options":[{"value":"","label":label(r,"filter.all")?},
            {"value":"unknown","label":label(r,"status.unknown")?},
            {"value":"completed","label":label(r,"status.completed")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        result["useSearchForFilters"] = json!(true);
    }
    Ok(result)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let (query, status) = if search {
        (
            args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            args["filters"]["status"].as_str().unwrap_or(""),
        )
    } else if args["listingId"].as_str().unwrap_or("catalog") == "catalog" {
        (String::new(), "")
    } else {
        return Err("invalid_request");
    };
    if query.len() > 256 || !["", "unknown", "completed"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && (status.is_empty() || status == STATUS)
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || AUTHOR.to_lowercase().contains(&query)
            || DESCRIPTION.to_lowercase().contains(&query));
    Ok(list_out(if matches { vec![work()] } else { vec![] }, None))
}

fn work_id(v: &Value) -> Result<()> {
    if args_id(v, "mangaId")? == WORK {
        Ok(())
    } else {
        Err("invalid_request")
    }
}

fn details(v: &Value) -> Result<Value> {
    work_id(v)?;
    Ok(work())
}

const ARCHIVE: &str = "https://www.adventuresofsuperherogirl.com/archive/";

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

const HOST: &str = "www.adventuresofsuperherogirl.com";
const COVER: &str =
    "https://www.adventuresofsuperherogirl.com/wp-content/uploads/2014/05/shg001.jpg";
const PREFIX: &str = "shg-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn strip_number(key: &str) -> bool {
    (2..=4).contains(&key.len())
        && key.bytes().all(|c| c.is_ascii_digit())
        && key.parse::<u16>().is_ok_and(|n| n > 0)
}

fn strip_key(path: &str) -> Option<&str> {
    let key = path.strip_prefix("/comic/")?.trim_end_matches('/');
    strip_number(key).then_some(key)
}

fn article(key: &str) -> String {
    format!("{BASE}/comic/{key}/")
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let doc = document(ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for link in doc.all("#archive-page a[href]")? {
        let Ok(url) = port_support::absolute(ARCHIVE, &link.attr("href")?) else {
            continue;
        };
        if url.host_str() != Some(HOST) || url.port().is_some() || url.query().is_some() {
            continue;
        }
        let Some(key) = strip_key(url.path()) else {
            continue;
        };
        if seen.insert(key.to_string()) {
            rows.push(C {
                id: format!("{PREFIX}{key}"),
                title: format!("#{key}"),
                url: article(key),
                order: rows.len(),
                locked: false,
            });
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    chapter_rows(v, rows)
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && url.query().is_none()
        && url.path().starts_with("/wp-content/uploads/")
        && url.path().rsplit_once('/').is_some_and(|(_, file)| {
            file.starts_with("shg")
                && file
                    .rsplit_once('.')
                    .is_some_and(|(_, ext)| matches!(ext, "jpg" | "jpeg" | "png" | "webp" | "gif"))
        })
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id
        .strip_prefix(PREFIX)
        .filter(|s| strip_number(s))
        .ok_or("invalid_request")?;
    let article = article(key);
    let doc = document(&article)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for im in doc.all("#comic img[src]")? {
        let mut url = port_support::absolute(&article, &im.attr("src")?)?;
        // The old WordPress archive embeds HTTP links to its own HTTPS site.
        if url.host_str() == Some(HOST) && url.scheme() == "http" && url.port().is_none() {
            url.set_scheme("https").map_err(|_| "parse_error")?;
        }
        if let Ok(url) = image_url(url.as_str()) {
            if is_picture(&url) && seen.insert(url.to_string()) {
                pages.push(page_value(id, pages.len(), url.as_str()));
            }
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
