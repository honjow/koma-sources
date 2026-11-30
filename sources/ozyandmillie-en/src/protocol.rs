const WORK: &str = "om:main";
const AUTHOR: &str = "Dana Simpson";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Friendship", "Comedy"];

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

const ARCHIVE: &str = "https://ozyandmillie.org/1998/index.html";

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn is_picture_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpeg" | "jpg" | "png" | "webp" | "gif"
        )
    })
}

const HOST: &str = "ozyandmillie.org";
const COVER: &str = "https://ozyandmillie.org/om2018cover.png";
const CHAPTER: &str = "om-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn valid_year(s: &str) -> Option<u16> {
    let year = s.parse().ok()?;
    (s.len() == 4 && (1998..=2008).contains(&year)).then_some(year)
}

fn year_url(year: u16) -> String {
    format!("{BASE}/{year}/index.html")
}

fn day_directory(path: &str) -> Option<(&str, u16)> {
    let (year, rest) = path.strip_prefix('/')?.split_once('/')?;
    let year = valid_year(year)?;
    let (day, file) = rest.split_once('/')?;
    let (month, date) = day.split_once('-')?;
    if month.len() != 2
        || date.len() != 2
        || !day.bytes().all(|ch| ch.is_ascii_digit() || ch == b'-')
        || !month.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))
        || !date.parse::<u8>().is_ok_and(|n| (1..=31).contains(&n))
    {
        return None;
    }
    Some((path.strip_suffix(file)?, year))
}

fn is_strip(doc: &Url) -> Option<u16> {
    if doc.query().is_some() || doc.fragment().is_some() {
        return None;
    }
    let (dir, year) = day_directory(doc.path())?;
    (doc.path().strip_prefix(dir)? == "index.html").then_some(year)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    // Each date index is a native, bounded table of linked strips.
    let rows = (1998..=2008)
        .enumerate()
        .map(|(order, year)| C {
            id: format!("{CHAPTER}{year}"),
            title: year.to_string(),
            url: year_url(year),
            order,
            locked: false,
        })
        .collect();
    chapter_rows(v, rows)
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let year = id
        .strip_prefix(CHAPTER)
        .and_then(valid_year)
        .ok_or("invalid_request")?;
    let index = year_url(year);
    let doc = document(&index)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for row in doc.all("#striplist .stripitem .striptitle a[href]")? {
        let Ok(url) = port_support::absolute(&index, &row.attr("href")?) else {
            continue;
        };
        let Ok(url) = image_url(url.as_str()) else {
            continue;
        };
        if is_strip(&url) == Some(year) && seen.insert(url.to_string()) {
            pages.push(page_value(id, pages.len(), &format!("{url}#koma-page")));
        }
    }
    Ok(pages)
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && url.query().is_none()
        && (url.as_str() == COVER
            || day_directory(url.path()).is_some_and(|(dir, _)| {
                url.path()
                    .strip_prefix(dir)
                    .is_some_and(|name| !name.contains('/') && is_picture_path(name))
            }))
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        url.set_fragment(None);
        if is_strip(&url).is_none() {
            return Err("invalid_request");
        }
        let (expected_dir, _) = day_directory(url.path()).ok_or("invalid_request")?;
        let source = document(url.as_str())?
            .one("#strip img#comicimg[src]")
            .ok_or("chapter_unavailable")?
            .attr("src")?;
        let image = port_support::absolute(url.as_str(), &source)?;
        if !image.path().starts_with(expected_dir) {
            return Err("invalid_request");
        }
        url = image_url(image.as_str())?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
