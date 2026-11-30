const WORK: &str = "hg:main";
const AUTHOR: &str = "Brianne Drouhard";
const STATUS: &str = "hiatus";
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
            {"value":"hiatus","label":label(r,"status.hiatus")?},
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
    if query.len() > 256 || !["", "hiatus", "completed"].contains(&status) {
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

const ARCHIVE: &str = "https://www.harpygee.com/comic/archive";
const COVER: &str = "https://www.harpygee.com/comics/1409625851-cover.jpg";
const CHAPTER_PREFIX: &str = "hg-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == "www.harpygee.com"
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
    if url.scheme() != "https" || !allowed_image_host(url.host_str()?) {
        return None;
    }
    page_key(url.path()).map(String::from)
}

struct ChapterStart {
    title: String,
    position: usize,
}

struct Archive {
    pages: Vec<String>,
    starts: Vec<ChapterStart>,
}

fn story_page(key: &str) -> bool {
    // These two archive entries are annual author updates after Chapter Six.
    !matches!(key, "end-of-2025" | "hello-2026")
}

fn archive() -> Result<Archive> {
    let doc = document(ARCHIVE)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for option in doc.all("select[name=comic] option[value]")? {
        let Some(key) = option.attr("value").ok().and_then(|href| comic_key(&href)) else {
            continue;
        };
        if story_page(&key) && seen.insert(key.clone()) {
            pages.push(key);
        }
    }
    let mut starts = vec![];
    for heading in doc.all(".cc-storyline-header a[href]")? {
        let title = heading.text()?;
        let Some(first) = heading.attr("href").ok().and_then(|href| comic_key(&href)) else {
            continue;
        };
        // The guest collections overlap numbered story arcs in the main dropdown.
        // Preserve their placement there and use only the story and special headings as boundaries.
        if !title.starts_with("Chapter ")
            && !matches!(first.as_str(), "bad-medicine" | "dough-see-dough-pt-1")
        {
            continue;
        }
        let position = pages
            .iter()
            .position(|p| *p == first)
            .ok_or("parse_error")?;
        if starts
            .last()
            .is_some_and(|prev: &ChapterStart| prev.position >= position)
        {
            return Err("parse_error");
        }
        starts.push(ChapterStart { title, position });
    }
    if starts.first().is_none_or(|first| first.position != 0) {
        return Err("parse_error");
    }
    Ok(Archive { pages, starts })
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let Archive { pages, starts } = archive()?;
    let mut chapters: Vec<_> = starts
        .into_iter()
        .enumerate()
        .map(|(order, start)| C {
            id: format!("{CHAPTER_PREFIX}{}", pages[start.position]),
            title: start.title,
            url: article(&pages[start.position]),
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
    let Archive { pages, starts } = archive()?;
    let (index, start) = starts
        .iter()
        .enumerate()
        .find(|(_, start)| pages[start.position] == key)
        .ok_or("not_found")?;
    let end = starts
        .get(index + 1)
        .map_or(pages.len(), |next| next.position);
    Ok(pages[start.position..end]
        .iter()
        .enumerate()
        .map(|(i, id)| page_value(chapter, i, &format!("{}#koma-page", article(id))))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    let Some(file) = url.path().strip_prefix("/comics/") else {
        return false;
    };
    url.fragment().is_none()
        && !file.contains('/')
        && file.rsplit_once('.').is_some_and(|(_, ext)| {
            ["jpg", "jpeg", "png", "webp", "gif"]
                .iter()
                .any(|x| ext.eq_ignore_ascii_case(x))
        })
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") {
        if !page_key(url.path()).is_some_and(story_page) || url.query().is_some() {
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
