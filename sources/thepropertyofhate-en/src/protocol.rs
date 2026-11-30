const WORK: &str = "tpoh:main";
const AUTHOR: &str = "Sarah Jolley";
const STATUS: &str = "ongoing";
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
            {"value":"ongoing","label":label(r,"status.ongoing")?},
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
    if query.len() > 256 || !["", "ongoing", "completed"].contains(&status) {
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

const ARCHIVE: &str = "https://jolleycomics.com/TPoH/";
const COVER: &str = "https://jolleycomics.com/comics/tpoh_547dfae6a2683.jpg";
const HOST: &str = "jolleycomics.com";

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site_url(path: &str) -> Result<Url> {
    let url = port_support::absolute(BASE, path)?;
    image_url(url.as_str())
}

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<Vec<C>> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok(rows)
}

fn number(text: &str) -> Option<usize> {
    text.parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n <= 10000 && n.to_string() == text)
}

fn is_picture_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpeg" | "jpg" | "png" | "webp" | "gif"
        )
    })
}

const CHAPTER: &str = "tpoh-ch:";

fn key(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

fn chapter_url(chapter: &str) -> String {
    format!("{ARCHIVE}{chapter}/")
}

fn route(url: &Url) -> Option<(&str, Option<usize>)> {
    if url.query().is_some() {
        return None;
    }
    let (chapter, suffix) = url.path().strip_prefix("/TPoH/")?.split_once('/')?;
    if !key(chapter) {
        return None;
    }
    if suffix.is_empty() {
        Some((chapter, None))
    } else {
        Some((chapter, Some(number(suffix)?)))
    }
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for node in doc.require("select.jumpbox")?.all("option")? {
        let path = node.attr("value")?;
        if !path.starts_with("/TPoH/") {
            continue;
        }
        let url = site_url(&path)?;
        let Some((chapter, page)) = route(&url) else {
            continue;
        };
        if !seen.insert(chapter.to_string()) {
            continue;
        }
        let text = node.text()?;
        let title = if page.is_some() {
            // The open chapter is represented by numbered options in its optgroup.
            text.split_once(" : Page ")
                .map_or(text.as_str(), |(name, _)| name)
        } else {
            text.as_str()
        };
        rows.push(C {
            id: format!("{CHAPTER}{chapter}"),
            title: title.to_string(),
            url: chapter_url(chapter),
            order: rows.len() + 1,
        });
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    chapter_rows(v, rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let chapter = id
        .strip_prefix(CHAPTER)
        .filter(|s| key(s))
        .ok_or("invalid_request")?;
    let doc = document(&chapter_url(chapter))?;
    let mut seen = BTreeSet::new();
    let mut pages = vec![];
    for node in doc.require("select.jumpbox")?.all("option")? {
        let path = node.attr("value")?;
        if !path.starts_with("/TPoH/") {
            continue;
        }
        let mut url = site_url(&path)?;
        if let Some((owner, Some(page))) = route(&url) {
            if owner == chapter && seen.insert(page) {
                url.set_fragment(Some("koma-page"));
                pages.push(page_value(id, pages.len(), url.as_str()));
            }
        }
    }
    Ok(pages)
}

fn comic_image(url: &Url) -> bool {
    url.query().is_none()
        && url.fragment().is_none()
        && url
            .path()
            .strip_prefix("/comics/tpoh_")
            .is_some_and(|s| !s.contains('/'))
        && is_picture_path(url.path())
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        if !matches!(route(&url), Some((_, Some(_)))) {
            return Err("invalid_request");
        }
        url.set_fragment(None);
        let doc = document(url.as_str())?;
        let src = doc.require(".comic_comic > img")?.attr("src")?;
        url = site_url(&src)?;
    }
    if !comic_image(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
