const WORK: &str = "mp:main";
const AUTHOR: &str = "Magnolia Porter Siddell";
const STATUS: &str = "completed";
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

const ARCHIVE: &str = "https://www.monster-pulse.com/comic/archive";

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

const HOST: &str = "www.monster-pulse.com";
const COVER: &str = "https://www.monster-pulse.com/comics/1455537334-firstpage.jpg";
const CHAPTER: &str = "mp-ch:";
const FINALE: &str = "page-68-chapter-40-the-end";

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn comic_key(path: &str) -> Option<&str> {
    let key = path.strip_prefix("/comic/")?.trim_end_matches('/');
    valid_slug(key).then_some(key)
}

fn local_key(link: &str) -> Option<String> {
    let url = port_support::absolute(BASE, link).ok()?;
    let url = image_url(url.as_str()).ok()?;
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    comic_key(url.path()).map(String::from)
}

fn article(key: &str) -> String {
    format!("{BASE}/comic/{key}")
}

struct Start {
    key: String,
    title: String,
}

fn starts(doc: &Node) -> Result<Vec<Start>> {
    let mut rows = vec![];
    for row in doc.all(".cc-storyline-header a[href]")? {
        let title = row.text()?;
        let Some(n) = title
            .strip_prefix("Chapter ")
            .and_then(|s| s.split_once(':'))
            .and_then(|(s, _)| s.parse::<usize>().ok())
        else {
            continue;
        };
        if n != rows.len() + 1 || n > 40 {
            return Err("parse_error");
        }
        let key = local_key(&row.attr("href")?).ok_or("parse_error")?;
        rows.push(Start { key, title });
    }
    if rows.len() != 40 {
        return Err("parse_error");
    }
    Ok(rows)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let rows = starts(&document(ARCHIVE)?)?
        .into_iter()
        .enumerate()
        .map(|(order, start)| C {
            id: format!("{CHAPTER}{}", start.key),
            title: start.title,
            url: article(&start.key),
            order,
            locked: false,
        })
        .collect();
    chapter_rows(v, rows)
}

fn number_prefix(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_digit)
}

fn story_page(key: &str) -> bool {
    // Several official pages have misspelled chapter slugs or a standalone page
    // number. Retain those numbered pages and the two verified nonstandard keys.
    matches!(key, "mp9page27" | "chapter-29-end")
        || key
            .strip_prefix("page-")
            .or_else(|| key.strip_prefix("pages-"))
            .is_some_and(number_prefix)
        || key
            .strip_prefix("chapter-")
            .and_then(|s| s.split_once("-page-"))
            .is_some_and(|(n, p)| {
                n.parse::<u8>().is_ok_and(|n| (1..=40).contains(&n)) && number_prefix(p)
            })
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id
        .strip_prefix(CHAPTER)
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let doc = document(ARCHIVE)?;
    let boundaries = starts(&doc)?;
    let chapter = boundaries
        .iter()
        .position(|b| b.key == key)
        .ok_or("not_found")?;
    let stop = boundaries.get(chapter + 1).map(|s| s.key.as_str());
    let mut entered = false;
    let mut ended = false;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for option in doc.all("select[name=comic] option[value]")? {
        let Some(page) = option
            .attr_bounded("value", 512)
            .ok()
            .and_then(|href| local_key(&href))
        else {
            continue;
        };
        if !entered && page != key {
            continue;
        }
        entered = true;
        if stop == Some(&page) {
            ended = true;
            break;
        }
        if (page == key || story_page(&page)) && seen.insert(page.clone()) {
            pages.push(page_value(
                id,
                pages.len(),
                &format!("{}#koma-page", article(&page)),
            ));
        }
        if page == FINALE && stop.is_none() {
            ended = true;
            break;
        }
    }
    if !ended || pages.is_empty() {
        return Err("parse_error");
    }
    Ok(pages)
}

fn is_picture(u: &Url) -> bool {
    u.query().is_none()
        && u.fragment().is_none()
        && u.path()
            .strip_prefix("/comics/")
            .is_some_and(|s| !s.contains('/') && is_picture_path(s))
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        url.set_fragment(None);
        if url.query().is_some() || comic_key(url.path()).is_none() {
            return Err("invalid_request");
        }
        let source = document(url.as_str())?
            .one("#cc-comicbody img#cc-comic[src]")
            .ok_or("chapter_unavailable")?
            .attr("src")?;
        url = image_url(port_support::absolute(url.as_str(), &source)?.as_str())?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
