const WORK: &str = "lackadaisy:main";
const AUTHOR: &str = "Tracy J. Butler";
const STATUS: &str = "hiatus";
const TAGS: &[&str] = &["Historical Fiction", "Crime", "Comedy"];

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

const ARCHIVE: &str = "https://lackadaisy.com/archive.php";
const COVER: &str = "https://www.lackadaisy.com/comic/1208399203.jpg";
const HOST: &str = "lackadaisy.com";

fn allowed_image_host(host: &str) -> bool {
    host == HOST || host == "www.lackadaisy.com"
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

fn is_picture_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpeg" | "jpg" | "png" | "webp" | "gif"
        )
    })
}

const CHAPTER: &str = "lackadaisy-volume:";

fn number(s: &str) -> Option<usize> {
    s.parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n < 10000 && n.to_string() == s)
}

fn comic_id(u: &Url) -> Option<&str> {
    if u.host_str() != Some(HOST) || u.path() != "/comic.php" {
        return None;
    }
    let id = u.query()?.strip_prefix("comicid=")?;
    number(id).map(|_| id)
}

fn volumes(doc: &Node) -> Result<Vec<(usize, Node)>> {
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for section in doc.require("#archive-list")?.all(".group")? {
        let title = section.require("h3")?.text()?;
        if let Some(i) = title.strip_prefix("Volume ").and_then(number) {
            if seen.insert(i) {
                rows.push((i, section));
            }
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    for (volume, section) in volumes(&doc)? {
        let url = site_url(
            &section
                .require("a[href^='comic.php?comicid=']")?
                .attr("href")?,
        )?;
        comic_id(&url).ok_or("parse_error")?;
        rows.push(C {
            id: format!("{CHAPTER}{volume}"),
            title: format!("Volume {volume}"),
            url: url.to_string(),
            order: rows.len() + 1,
        });
    }
    chapter_rows(v, rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let volume = id
        .strip_prefix(CHAPTER)
        .and_then(number)
        .ok_or("invalid_request")?;
    let doc = document(ARCHIVE)?;
    let (_, section) = volumes(&doc)?
        .into_iter()
        .find(|(i, _)| *i == volume)
        .ok_or("chapter_unavailable")?;
    let mut seen = BTreeSet::new();
    let mut pages = vec![];
    for link in section.all("a[href^='comic.php?comicid=']")? {
        let u = site_url(&link.attr("href")?)?;
        let key = comic_id(&u).ok_or("parse_error")?;
        if seen.insert(key.to_string()) {
            pages.push(page_value(id, key, pages.len(), &format!("{u}#koma-page")));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if u.fragment() == Some("koma-page") {
        comic_id(&u).ok_or("invalid_request")?;
        u.set_fragment(None);
        let doc = document(u.as_str())?;
        let src = doc.require("#exhibit > img")?.attr("src")?;
        u = site_url(&src)?;
    }
    if u.fragment().is_some()
        || u.query().is_some()
        || !u
            .path()
            .strip_prefix("/comic/")
            .is_some_and(|p| !p.contains('/'))
        || !is_picture_path(u.path())
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
