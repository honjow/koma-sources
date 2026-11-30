const WORK: &str = "housepets:main";
const HOST: &str = "rickgriffinstudios.com";
const CHAPTER: &str = "housepets-strip:";
const ARCHIVE: &str = "https://rickgriffinstudios.com/housepets/archive/";
const COVER: &str = "https://rickgriffinstudios.com/your_content/housepets/comics/0001/2008-06-02-when-boredom-strikes.png";
const STATUS: &str = "unknown";
const IMAGE_ROOT: &str = "/your_content/housepets/comics/";
const AUTHORS: &[&str] = &["Rick Griffin"];
const TAGS: &[&str] = &["Comedy", "Slice of Life", "Animals"];
const KEYWORDS: &[&str] = &["Peanut", "Grape", "Babylon Gardens"];

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site_url(path: &str) -> Result<Url> {
    image_url(port_support::absolute(BASE, path)?.as_str())
}

fn is_picture(url: &Url) -> bool {
    url.path().starts_with(IMAGE_ROOT)
        && url.fragment().is_none()
        && url.query().is_none()
        && url.path().rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "gif"
            )
        })
}

fn order_chapters(v: &Value, mut rows: Vec<C>) -> Result<Vec<C>> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok(rows)
}

fn direct_image(u: &Url) -> Result<Value> {
    if !is_picture(u) {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}

fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["url"] = json!(ARCHIVE);
    row["authors"] = json!(AUTHORS);
    row["status"] = json!(STATUS);
    row["tags"] = json!(TAGS);
    row["description"] = json!(DESCRIPTION);
    row
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"popular","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"status","type":"select","scope":"search",
        "name":label(r,"filter.status")?,"default":"",
        "options":[{"value":"","label":label(r,"filter.all")?},
            {"value":"ongoing","label":label(r,"status.ongoing")?},
            {"value":"completed","label":label(r,"status.completed")?},
            {"value":"hiatus","label":label(r,"status.hiatus")?},{"value":"unknown","label":label(r,"status.unknown")?}]}]});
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
    } else if args["listingId"].as_str().unwrap_or("popular") == "popular" {
        (String::new(), "")
    } else {
        return Err("invalid_request");
    };
    if query.len() > 256 || !["", "ongoing", "completed", "hiatus", "unknown"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && (status.is_empty() || status == STATUS)
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || AUTHORS
                .iter()
                .chain(KEYWORDS)
                .any(|s| s.to_lowercase().contains(&query))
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

const INDEX: &str = "https://rickgriffinstudios.com/housepets/comic/page_info_list.json";

fn strip_key(key: &str) -> bool {
    (4..=7).contains(&key.len())
        && key.bytes().all(|byte| byte.is_ascii_digit())
        && key.bytes().any(|byte| byte != b'0')
}

fn original(key: &str, filename: &str) -> Result<Url> {
    if !strip_key(key)
        || filename.is_empty()
        || filename.len() > 100
        || filename.contains("..")
        || !filename
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err("invalid_request");
    }
    let url = site_url(&format!("{IMAGE_ROOT}{key}/{filename}"))?;
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let json: Value = serde_json::from_str(&http(INDEX)?).map_err(|_| "parse_error")?;
    let items = json["page_info_list"].as_array().ok_or("parse_error")?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    // This is the same static index the official infinite reader uses.
    // Carry ordered file names with the chapter to avoid per-strip fetches.
    for item in items {
        let code = item["page_name"]
            .as_str()
            .filter(|key| strip_key(key))
            .ok_or("parse_error")?;
        let names = item["image_file_names"].as_array().ok_or("parse_error")?;
        if names.is_empty() || !seen.insert(code) {
            continue;
        }
        if names.len() > 32 {
            return Err("result_too_large");
        }
        let names = names
            .iter()
            .map(|value| {
                let filename = value.as_str().ok_or("parse_error")?;
                original(code, filename).map_err(|_| "parse_error")?;
                Ok(filename)
            })
            .collect::<Result<Vec<_>>>()?;
        let title = item["Title"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(code);
        rows.push(C {
            id: format!("{CHAPTER}{code}:{}", names.join(",")),
            title: title.to_string(),
            url: format!("{BASE}/housepets/comic/{code}/"),
            order: rows.len() + 1,
        });
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    order_chapters(v, rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (code, files) = id
        .strip_prefix(CHAPTER)
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let mut pages = vec![];
    for name in files.split(',') {
        if pages.len() >= 32 {
            return Err("invalid_request");
        }
        let img = original(code, name)?;
        // The page ID tracks the original strip and page position.
        pages.push(page_value(
            &format!("{CHAPTER}{code}"),
            &(pages.len() + 1).to_string(),
            pages.len(),
            img.as_str(),
        ));
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    let path = url
        .path()
        .strip_prefix(IMAGE_ROOT)
        .ok_or("invalid_request")?;
    let (code, filename) = path.split_once('/').ok_or("invalid_request")?;
    if original(code, filename)? != url {
        return Err("invalid_request");
    }
    direct_image(&url)
}
