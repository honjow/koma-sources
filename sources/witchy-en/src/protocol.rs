const WORK: &str = "witchy:main";
const HOST: &str = "www.witchycomic.com";
const CHAPTER: &str = "witchy-chapter:";
const ARCHIVE: &str = "https://www.witchycomic.com/comic/archive";
const COVER: &str = "https://www.witchycomic.com/comics/ch1-p1.jpg";
const STATUS: &str = "hiatus";
const IMAGE_ROOT: &str = "/comics/";
const AUTHORS: &[&str] = &["Ariel Slamet Ries"];
const TAGS: &[&str] = &["Fantasy", "Adventure"];
const KEYWORDS: &[&str] = &["Nyneve", "Hyalin"];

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
            {"value":"hiatus","label":label(r,"status.hiatus")?}]}]});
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
    if query.len() > 256 || !["", "ongoing", "completed", "hiatus"].contains(&status) {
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

const PAGE_LINKS: &str = ".cc-storyline-pagethumb a[href]";

fn included_section(title: &str) -> bool {
    title
        .strip_prefix("Chapter ")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn included_page(key: &str) -> bool {
    // The publisher uses numeric aliases for pages 43, 49 and 83, and
    // the suffix -2 is the canonical page-360 route.
    matches!(key, "683" | "726" | "999" | "page-360-2")
        || key
            .strip_prefix("page-")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn comic_key(url: &Url) -> Option<&str> {
    let key = url.path().strip_prefix("/comic/")?;
    (!key.is_empty()
        && key.len() <= 220
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
        && url.query().is_none()
        && url.fragment().is_none())
    .then_some(key)
}

fn comic_url(raw: &str) -> Result<Url> {
    let url = site_url(raw)?;
    if comic_key(&url).is_none() {
        return Err("parse_error");
    }
    Ok(url)
}

fn section_heading(section: &Node) -> Result<Option<(String, Url)>> {
    let Some(heading) = section.one(".cc-storyline-header a[href]") else {
        return Ok(None);
    };
    Ok(Some((heading.text()?, comic_url(&heading.attr("href")?)?)))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let archive = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for section in archive.all(".cc-storyline-contain")? {
        let Some((title, url)) = section_heading(&section)? else {
            continue;
        };
        let key = comic_key(&url).ok_or("parse_error")?;
        if included_section(&title) && seen.insert(key.to_string()) {
            rows.push(C {
                id: format!("{CHAPTER}{key}"),
                title,
                url: url.to_string(),
                order: rows.len() + 1,
            });
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    order_chapters(v, rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let key = id.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let requested = comic_url(&format!("/comic/{key}")).map_err(|_| "invalid_request")?;
    if comic_key(&requested) != Some(key) {
        return Err("invalid_request");
    }
    // The official archive supplies all page routes in one response. Fetch
    // each article's original image only when the host requests that page.
    let archive = document(ARCHIVE)?;
    for section in archive.all(".cc-storyline-contain")? {
        let Some((title, url)) = section_heading(&section)? else {
            continue;
        };
        if url != requested || !included_section(&title) {
            continue;
        }
        let mut pages = vec![];
        let mut seen = BTreeSet::new();
        for link in section.all(PAGE_LINKS)? {
            let url = comic_url(&link.attr("href")?)?;
            let key = comic_key(&url).ok_or("parse_error")?;
            if included_page(key) && seen.insert(key.to_string()) {
                pages.push(page_value(id, key, pages.len(), url.as_str()));
            }
        }
        return Ok(pages);
    }
    Err("chapter_unavailable")
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if is_picture(&url) {
        return direct_image(&url);
    }
    let key = comic_key(&url)
        .filter(|k| included_page(k))
        .ok_or("invalid_request")?;
    if args_id(v, "pageId")?.rsplit_once(':').map(|(_, tail)| tail) != Some(key) {
        return Err("invalid_request");
    }
    let record = document(url.as_str())?;
    let img = record
        .one("#cc-comicbody img#cc-comic[src]")
        .ok_or("chapter_unavailable")?;
    direct_image(&site_url(&img.attr("src")?)?)
}
