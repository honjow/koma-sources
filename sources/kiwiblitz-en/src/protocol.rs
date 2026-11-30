const WORK: &str = "kb:main";
const AUTHOR: &str = "Mary Cagle";
const STATUS: &str = "hiatus";
const TAGS: &[&str] = &["Science fiction", "Adventure"];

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
            {"value":STATUS,"label":label(r,"status.hiatus")?},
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

const ARCHIVE: &str = "https://www.kiwiblitz.com/comic/archive";
const COVER: &str = "https://www.kiwiblitz.com/comicsthumbs/1606630526-track01.jpg";
const CHAPTER_PREFIX: &str = "kb-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == "www.kiwiblitz.com"
}

fn page_key(path: &str) -> Option<&str> {
    let id = path.strip_prefix("/comic/")?.trim_end_matches('/');
    valid_slug(id).then_some(id)
}

fn article(id: &str) -> String {
    format!("{BASE}/comic/{id}")
}

fn comic_key(link: &str) -> Option<String> {
    let url = port_support::absolute(BASE, link).ok()?;
    if url.scheme() != "https" || url.host_str() != Some("www.kiwiblitz.com") {
        return None;
    }
    page_key(url.path()).map(String::from)
}

struct Track {
    title: String,
    start: usize,
}

struct Archive {
    pages: Vec<String>,
    tracks: Vec<Track>,
}

fn archive() -> Result<Archive> {
    let doc = document(ARCHIVE)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for option in doc.all("select[name=comic] option[value]")? {
        let Some(key) = option.attr("value").ok().and_then(|href| comic_key(&href)) else {
            continue;
        };
        if seen.insert(key.clone()) {
            pages.push(key);
        }
    }
    let mut tracks = vec![];
    for heading in doc.all(".cc-storyline-header a[href]")? {
        let title = heading.text()?;
        // Sidebar groups such as Art inserts also appear in the main chronological select.
        // Only the numbered Track headings set boundaries, so those pages remain in order.
        if !title
            .strip_prefix("Track ")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let Some(first) = heading.attr("href").ok().and_then(|href| comic_key(&href)) else {
            return Err("parse_error");
        };
        let start = pages
            .iter()
            .position(|p| *p == first)
            .ok_or("parse_error")?;
        if tracks
            .last()
            .is_some_and(|prev: &Track| prev.start >= start)
        {
            return Err("parse_error");
        }
        tracks.push(Track { title, start });
    }
    if tracks.first().is_none_or(|first| first.start != 0) {
        return Err("parse_error");
    }
    Ok(Archive { tracks, pages })
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let Archive { tracks, pages } = archive()?;
    let mut chapters: Vec<_> = tracks
        .into_iter()
        .enumerate()
        .map(|(order, track)| C {
            id: format!("{CHAPTER_PREFIX}{}", pages[track.start]),
            title: track.title,
            url: article(&pages[track.start]),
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
    let key = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let Archive { tracks, pages } = archive()?;
    let (index, track) = tracks
        .iter()
        .enumerate()
        .find(|(_, track)| pages[track.start] == key)
        .ok_or("not_found")?;
    let end = tracks.get(index + 1).map_or(pages.len(), |next| next.start);
    Ok(pages[track.start..end]
        .iter()
        .enumerate()
        .map(|(i, id)| page_value(chapter, i, &format!("{}#koma-page", article(id))))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && url
            .path()
            .strip_prefix("/comics/")
            .or_else(|| url.path().strip_prefix("/comicsthumbs/"))
            .is_some_and(|file| {
                valid_slug(file)
                    && file.rsplit_once('.').is_some_and(|(_, ext)| {
                        ["jpg", "jpeg", "png", "gif", "webp"]
                            .iter()
                            .any(|x| ext.eq_ignore_ascii_case(x))
                    })
            })
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        if page_key(url.path()).is_none() || url.query().is_some() {
            return Err("invalid_request");
        }
        url.set_fragment(None);
        let src = document(url.as_str())?
            .one("#cc-comicbody img#cc-comic[src]")
            .ok_or("chapter_unavailable")?
            .attr("src")?;
        url = image_url(port_support::absolute(url.as_str(), &src)?.as_str())?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
