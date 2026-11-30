const WORK: &str = "phd:main";
const AUTHOR: &str = "Jorge Cham";
const STATUS: &str = "unknown";
const TAGS: &[&str] = &["Academic life", "Comic strip"];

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
            {"value":STATUS,"label":label(r,"status.unknown")?},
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
    if query.len() > 256 || !["", STATUS, "completed"].contains(&status) {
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

const ARCHIVE: &str = "https://phdcomics.com/comics/archive_list.php";
const COVER: &str = "https://phdcomics.com/comics/archive/phd1027.gif";
const CHAPTER_PREFIX: &str = "phd-year:";

fn allowed_image_host(host: &str) -> bool {
    host == "phdcomics.com"
}

fn strip_id(url: &Url) -> Option<String> {
    if !matches!(url.host_str(), Some("phdcomics.com" | "www.phdcomics.com"))
        || url.path() != "/comics/archive.php"
    {
        return None;
    }
    let id = url.query()?.strip_prefix("comicid=")?;
    (id.len() <= 8 && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .then(|| id.to_string())
}

fn article(id: &str) -> String {
    format!("{BASE}/comics/archive.php?comicid={id}")
}

type Archive = alloc::collections::BTreeMap<u16, Vec<String>>;

fn archive() -> Result<Archive> {
    let doc = document(ARCHIVE)?;
    let mut years = Archive::new();
    let mut seen = BTreeSet::new();
    for a in doc.all("table[width='190'] a[href*='/comics/archive.php?comicid=']")? {
        let Some(id) = a
            .attr("href")
            .ok()
            .and_then(|href| port_support::absolute(ARCHIVE, &href).ok())
            .and_then(|url| strip_id(&url))
        else {
            continue;
        };
        let date = a.text()?;
        let Some(year) = date
            .trim()
            .rsplit('/')
            .next()
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|y| (1997..=9999).contains(y))
        else {
            continue;
        };
        if seen.insert(id.clone()) {
            years.entry(year).or_default().push(id);
        }
    }
    if years.is_empty() {
        return Err("parse_error");
    }
    Ok(years)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let mut chapters: Vec<_> = archive()?
        .into_iter()
        .enumerate()
        .map(|(order, (year, pages))| C {
            id: format!("{CHAPTER_PREFIX}{year}"),
            title: year.to_string(),
            url: article(&pages[0]),
            order,
            locked: false,
        })
        .collect();
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => chapters.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((chapters, None))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let year = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .and_then(|y| y.parse::<u16>().ok())
        .ok_or("invalid_request")?;
    let years = archive()?;
    let pages = years.get(&year).ok_or("not_found")?;
    Ok(pages
        .iter()
        .enumerate()
        .map(|(i, id)| page_value(chapter, i, &format!("{}#koma-page", article(id))))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && url
            .path()
            .strip_prefix("/comics/archive/")
            .is_some_and(|file| {
                valid_slug(file)
                    && file.rsplit_once('.').is_some_and(|(_, ext)| {
                        ["jpg", "jpeg", "png", "gif", "webp"]
                            .iter()
                            .any(|x| ext.eq_ignore_ascii_case(x))
                    })
            })
}

fn original(src: &str) -> Option<Url> {
    let mut url = port_support::absolute(BASE, src).ok()?;
    if url.port().is_some()
        || !matches!(url.host_str(), Some("phdcomics.com" | "www.phdcomics.com"))
    {
        return None;
    }
    // The legacy archive markup still uses HTTP and www, but the same originals
    // are served by the official HTTPS canonical host. Never request the old HTTP URL.
    url.set_scheme("https").ok()?;
    url.set_host(Some("phdcomics.com")).ok()?;
    is_picture(&url).then_some(url)
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        let id = strip_id(&url).ok_or("invalid_request")?;
        let doc = document(&article(&id))?;
        url = doc
            .all("img#comic[src]")?
            .into_iter()
            .filter_map(|img| img.attr("src").ok().and_then(|src| original(&src)))
            .next()
            .or_else(|| {
                doc.one("meta[property='og:image']")
                    .and_then(|meta| meta.attr("content").ok())
                    .and_then(|src| original(&src))
            })
            .ok_or("chapter_unavailable")?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
