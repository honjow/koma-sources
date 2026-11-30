const WORK: &str = "cp:main";
const AUTHOR: &str = "Kazu Kibuishi";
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

const ARCHIVE: &str = "https://www.boltcityproductions.com/copper";

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

const CDN: &str = "images.squarespace-cdn.com";
const SITE_IMAGES: &str = "/content/v1/5b2ad21eec4eb7ac75814ef9/";
const COVER: &str = "https://images.squarespace-cdn.com/content/v1/5b2ad21eec4eb7ac75814ef9/1587019981718-9838HOCNJW4X6OE4QL8N/copper_044_mountain.png";
const PREFIX: &str = "cp-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == CDN
}

fn comic_file(url: &Url) -> Option<(u16, &str)> {
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    let path = url.path().strip_prefix(SITE_IMAGES)?;
    let (folder, file) = path.split_once('/')?;
    if folder.is_empty() || file.contains('/') {
        return None;
    }
    let (stem, ext) = file.rsplit_once('.')?;
    if !matches!(ext, "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return None;
    }
    let (number, name) = stem.strip_prefix("copper_")?.split_once('_')?;
    let number = number.parse::<u16>().ok().filter(|n| *n > 0)?;
    Some((number, name))
}

struct Strip {
    number: u16,
    title: String,
    image: String,
}

fn strip_title(number: u16, stem: &str) -> String {
    match (number, stem) {
        (1, _) => "Rocket Pack Fantasy".into(),
        (_, "blue_v08webc") => "Blue".into(),
        (_, "waves1") => "Waves".into(),
        (_, "bigrobot1") => "Big Robot".into(),
        _ => stem
            .trim_end_matches("_web")
            .split('_')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let mut chars = s.chars();
                let mut word = String::new();
                if let Some(initial) = chars.next() {
                    word.extend(initial.to_uppercase());
                    word.push_str(chars.as_str());
                }
                word
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn strips() -> Result<Vec<Strip>> {
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    // The author’s gallery is newest-first. The large hero repeats strip 44
    // outside the gallery, so it is only used as the direct work cover.
    for node in doc.all("a.image-slide-anchor img.thumb-image[data-image]")? {
        let Ok(url) = image_url(&node.attr("data-image")?) else {
            continue;
        };
        let Some((number, name)) = comic_file(&url) else {
            continue;
        };
        if seen.insert(number) {
            rows.push(Strip {
                number,
                title: strip_title(number, name),
                image: url.to_string(),
            });
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    rows.reverse();
    Ok(rows)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let rows = strips()?
        .into_iter()
        .enumerate()
        .map(|(order, strip)| C {
            id: format!("{PREFIX}{}", strip.number),
            title: format!("{:02} · {}", strip.number, strip.title),
            url: ARCHIVE.into(),
            order,
            locked: false,
        })
        .collect();
    chapter_rows(v, rows)
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let number = id
        .strip_prefix(PREFIX)
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|n| *n > 0)
        .ok_or("invalid_request")?;
    let strip = strips()?
        .into_iter()
        .find(|s| s.number == number)
        .ok_or("not_found")?;
    Ok(vec![page_value(id, 0, &strip.image)])
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if comic_file(&url).is_none() {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
