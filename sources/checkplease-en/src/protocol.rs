const WORK: &str = "cpl:main";
const AUTHOR: &str = "Ngozi Ukazu";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Sports", "Romance", "Coming of age"];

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

const ARCHIVE: &str = "https://www.checkpleasecomic.com/archive/";

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= 160 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

fn is_picture_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpeg" | "jpg" | "png" | "webp" | "gif"
        )
    })
}

const SITE: &str = "www.checkpleasecomic.com";
const CDN: &str = "storage.ghost.io";
const IMAGE_PATH: &str = "/c/83/fd/83fdd47b-ade9-4d93-b679-7d7d0adf03c3/content/images/";
const COVER: &str = "https://storage.ghost.io/c/83/fd/83fdd47b-ade9-4d93-b679-7d7d0adf03c3/content/images/size/w1200/2026/10/3_promo-main-1.jpg";
const START: &str = "https://www.checkpleasecomic.com/freshman-year-1-eric-bittle/";
const CHAPTER: &str = "cpl-ch:";
const YEARS: &[(&str, &str)] = &[
    ("freshman-year-", "Freshman Year #"),
    ("sophomore-year-", "Sophomore Year #"),
    ("junior-year-", "Junior Year #"),
    ("senior-year-", "Senior Year #"),
];

fn allowed_image_host(host: &str) -> bool {
    host == CDN
}

fn year_title(key: &str) -> Option<&'static str> {
    let key = key.strip_prefix("check-please-").unwrap_or(key);
    YEARS
        .iter()
        .find(|(prefix, _)| {
            key.strip_prefix(prefix)
                .is_some_and(|n| n.as_bytes().first().is_some_and(u8::is_ascii_digit))
        })
        .map(|(_, title)| *title)
}

fn post_key(url: &Url) -> Option<&str> {
    let key = url.path().strip_prefix('/')?.strip_suffix('/')?;
    (url.scheme() == "https"
        && url.host_str() == Some(SITE)
        && url.port().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && valid_slug(key)
        && year_title(key).is_some())
    .then_some(key)
}

fn article(key: &str) -> String {
    format!("{BASE}/{key}/")
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let doc = document(START)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    // The first public comic's nav indexes each public issue in site order.
    // Its four numbered years exclude Frog Year, essays and unlinked print issues.
    for link in doc.all(".comic-nav__list a[data-comic-title][href]")? {
        let title = link.attr("data-comic-title")?;
        let Ok(url) = port_support::absolute(START, &link.attr("href")?) else {
            continue;
        };
        let Some(key) = post_key(&url) else {
            continue;
        };
        if !year_title(key).is_some_and(|prefix| title.starts_with(prefix)) {
            continue;
        }
        if seen.insert(key.to_string()) {
            rows.push(C {
                id: format!("{CHAPTER}{key}"),
                title,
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
    url.query().is_none()
        && url.fragment().is_none()
        && url.path().starts_with(IMAGE_PATH)
        && is_picture_path(url.path())
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id
        .strip_prefix(CHAPTER)
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let prefix = year_title(key).ok_or("invalid_request")?;
    let article = article(key);
    let doc = document(&article)?;
    let title = doc
        .one("h1.gh-article-title")
        .ok_or("chapter_unavailable")?
        .text()?;
    if !title.starts_with(prefix) {
        return Err("chapter_unavailable");
    }
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for node in doc.all("section.gh-content img[src]")? {
        let Ok(src) = node.attr("src") else {
            continue;
        };
        let Ok(origin) = port_support::absolute(&article, &src) else {
            continue;
        };
        let Ok(url) = image_url(origin.as_str()) else {
            continue;
        };
        if is_picture(&url) && seen.insert(url.to_string()) {
            rows.push(page_value(id, rows.len(), url.as_str()));
        }
    }
    Ok(rows)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
