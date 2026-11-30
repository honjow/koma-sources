const WORK: &str = "tds:main";
const AUTHOR: &str = "K. O’Neill";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Fantasy", "Friendship"];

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

const ARCHIVE: &str = "https://teadragonsociety.com/archive/";
const COVER: &str =
    "https://teadragonsociety.com/wp-content/uploads/2016/05/Front-Page-Splash-1.png";
const CHAPTER_PREFIX: &str = "tds-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == "teadragonsociety.com"
}

fn article_key(path: &str) -> Option<&str> {
    let key = path.strip_prefix("/comic/")?.trim_end_matches('/');
    let (kind, number) = key.split_once('-')?;
    (matches!(kind, "chapter" | "page") && number.parse::<u16>().is_ok_and(|n| n > 0))
        .then_some(key)
}

fn article(key: &str) -> String {
    format!("{BASE}/comic/{key}/")
}

fn archive() -> Result<Vec<Vec<String>>> {
    let doc = document(ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut chapters = Vec::<Vec<String>>::new();
    for a in doc.all(".comic-archive-list-wrap a[rel=bookmark][href]")? {
        let Ok(href) = a.attr("href") else { continue };
        let Ok(url) = port_support::absolute(ARCHIVE, &href) else {
            continue;
        };
        let Ok(url) = image_url(url.as_str()) else {
            continue;
        };
        let Some(key) = article_key(url.path()) else {
            continue;
        };
        if !seen.insert(key.to_string()) {
            continue;
        }
        if key.starts_with("chapter-") {
            chapters.push(vec![]);
        }
        chapters.last_mut().ok_or("parse_error")?.push(key.into());
    }
    if chapters.is_empty() {
        return Err("parse_error");
    }
    Ok(chapters)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let mut rows = vec![];
    for (order, pages) in archive()?.into_iter().enumerate() {
        let key = &pages[0];
        rows.push(C {
            id: format!("{CHAPTER_PREFIX}{key}"),
            title: format!("Chapter {}", key.trim_start_matches("chapter-")),
            url: article(key),
            order,
            locked: false,
        });
    }
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id.strip_prefix(CHAPTER_PREFIX).ok_or("invalid_request")?;
    let pages = archive()?
        .into_iter()
        .find(|pages| pages[0] == key)
        .ok_or("not_found")?;
    Ok(pages
        .iter()
        .enumerate()
        .map(|(i, key)| page_value(id, i, &format!("{}#koma-page", article(key))))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    url.path().starts_with("/wp-content/uploads/")
        && url.fragment().is_none()
        && url.path().rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpeg" | "jpg" | "png" | "webp" | "gif"
            )
        })
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page")
        && url.query().is_none()
        && article_key(url.path()).is_some()
    {
        url.set_fragment(None);
        let src = document(url.as_str())?
            .one("#comic img[src]")
            .ok_or("chapter_unavailable")?
            .attr("src")?;
        url = image_url(port_support::absolute(url.as_str(), &src)?.as_str())?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
