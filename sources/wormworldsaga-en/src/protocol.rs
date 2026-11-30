const WORK: &str = "wws:main";
const AUTHOR: &str = "Daniel Lieske";
const STATUS: &str = "unknown";
const TAGS: &[&str] = &["Fantasy", "Adventure"];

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

const ARCHIVE: &str = "https://www.wormworldsaga.com/";
const COVER: &str = "https://www.wormworldsaga.com/images/Background_Main_2022.jpg";
const CHAPTER_PREFIX: &str = "wws-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == "www.wormworldsaga.com"
}

fn chapter_key(key: &str) -> bool {
    matches!(key, "chapter5yxmas" | "chapterxysc")
        || key
            .strip_prefix("chapter")
            .is_some_and(|n| n.len() == 2 && n.parse::<u8>().is_ok_and(|n| n > 0))
}

fn article(key: &str) -> String {
    format!("{BASE}/chapters/{key}/en/")
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for node in doc.all("a[href] img.cover")? {
        let title = node.attr("alt")?;
        let Some(path) = node.attr("src").ok() else {
            continue;
        };
        let Some(key) = path
            .strip_prefix("images/ChapterCover_")
            .and_then(|s| s.strip_suffix(".png"))
        else {
            continue;
        };
        let key = format!("chapter{}", key.to_ascii_lowercase());
        if !chapter_key(&key) || !seen.insert(key.clone()) {
            continue;
        }
        rows.push(C {
            id: format!("{CHAPTER_PREFIX}{key}"),
            title: title.strip_prefix("Read ").unwrap_or(&title).into(),
            url: article(&key),
            order: rows.len(),
            locked: false,
        });
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn panel_path(url: &Url) -> bool {
    let Some((chapter, page)) = url
        .path()
        .strip_prefix("/chapters/")
        .and_then(|s| s.split_once("/panels/en/"))
    else {
        return false;
    };
    chapter_key(chapter)
        && valid_slug(page)
        && page.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "gif"
            )
        })
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let key = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .filter(|s| chapter_key(s))
        .ok_or("invalid_request")?;
    let article = article(key);
    let doc = document(&article)?;
    let mut seen = BTreeSet::new();
    let mut pages = vec![];
    for node in doc.all("img")? {
        for attr in ["data-src", "src"] {
            let Ok(src) = node.attr(attr) else { continue };
            let Ok(src) = port_support::absolute(&article, &src) else {
                continue;
            };
            let Ok(mut src) = image_url(src.as_str()) else {
                continue;
            };
            if let Some((prefix, name)) = src.path().split_once("/panels/EN/") {
                let path = format!("{prefix}/panels/en/{name}");
                src.set_path(&path);
            }
            if src.fragment().is_none()
                && src.query().is_none()
                && panel_path(&src)
                && src
                    .path()
                    .strip_prefix("/chapters/")
                    .and_then(|s| s.split_once('/'))
                    .is_some_and(|(dir, _)| dir == key)
            {
                if seen.insert(src.to_string()) {
                    pages.push(page_value(chapter, pages.len(), src.as_str()));
                }
                break;
            }
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if url.fragment().is_some()
        || url.query().is_some()
        || !(url.as_str() == COVER || panel_path(&url))
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
