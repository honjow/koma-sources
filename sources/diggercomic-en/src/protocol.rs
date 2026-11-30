const WORK: &str = "dg:main";
const AUTHOR: &str = "Ursula Vernon";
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

const ARCHIVE: &str = "https://diggercomic.com/blog/2007/02/01/wombat1-gnorf/";
const COVER: &str = "https://diggercomic.com/comics/2007-02-01-wombat1-gnorf.gif";
const CHAPTER_PREFIX: &str = "dg-ch:";

// These tag IDs are the twelve original chapter tags from the public WordPress API.
// Category 3 is Comic. Using both confines the reader to the original serial.
const CHAPTERS: &[(u8, &str)] = &[
    (4, "one"),
    (5, "two"),
    (7, "three"),
    (8, "four"),
    (9, "five"),
    (10, "six"),
    (11, "seven"),
    (12, "eight"),
    (13, "nine"),
    (14, "ten"),
    (17, "eleven"),
    (18, "twelve"),
];

// These three original story pages are present in the Comic archive and in
// the official reading sequence, but have no chapter tag. The other untagged
// entries in this period are illustrations or announcements.
const UNTAGGED_STORY_PAGES: &[(u8, &str)] = &[
    (14, "https://diggercomic.com/blog/2009/03/03/digger-560/"),
    (
        17,
        "https://diggercomic.com/blog/2009/08/27/wombat614-fiber/",
    ),
    (18, "https://diggercomic.com/blog/2011/02/08/digger-748/"),
];

fn allowed_image_host(host: &str) -> bool {
    host == "diggercomic.com"
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let mut chapters: Vec<_> = CHAPTERS
        .iter()
        .enumerate()
        .map(|(order, (tag, name))| C {
            id: format!("{CHAPTER_PREFIX}{tag}"),
            title: format!("{}", order + 1),
            url: format!("{BASE}/blog/tag/chapter-{name}/"),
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

fn comic_permalink(url: &Url) -> bool {
    if url.query().is_some() || url.host_str() != Some("diggercomic.com") {
        return false;
    }
    let Some(path) = url.path().strip_prefix("/blog/") else {
        return false;
    };
    let mut parts = path.trim_end_matches('/').split('/');
    for digits in [4, 2, 2] {
        if !parts
            .next()
            .is_some_and(|s| s.len() == digits && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return false;
        }
    }
    parts.next().is_some_and(valid_slug) && parts.next().is_none()
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let tag: u8 = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .and_then(|s| s.parse().ok())
        .filter(|tag| CHAPTERS.iter().any(|(id, _)| id == tag))
        .ok_or("invalid_request")?;
    let url = format!("{BASE}/wp-json/wp/v2/posts?categories=3&tags={tag}&per_page=100&order=asc&orderby=date&_fields=link");
    let rows: Vec<Value> = serde_json::from_str(&http(&url)?).map_err(|_| "parse_error")?;
    // Every published chapter fits in one WordPress result. Do not silently truncate a changed archive.
    if rows.len() >= 100 {
        return Err("result_too_large");
    }
    let mut links = vec![];
    let mut seen = BTreeSet::new();
    for row in rows {
        let href = row["link"].as_str().ok_or("parse_error")?;
        let url = image_url(href).map_err(|_| "parse_error")?;
        if url.fragment().is_some() || !comic_permalink(&url) {
            return Err("parse_error");
        }
        if seen.insert(href.to_string()) {
            links.push(href.to_string());
        }
    }
    for (_, href) in UNTAGGED_STORY_PAGES.iter().filter(|(id, _)| *id == tag) {
        if seen.insert(href.to_string()) {
            // The archive permalinks put the publishing date before the slug.
            let index = links
                .iter()
                .position(|link| link.as_str() > *href)
                .unwrap_or(links.len());
            links.insert(index, href.to_string());
        }
    }
    Ok(links
        .iter()
        .enumerate()
        .map(|(i, href)| page_value(chapter, i, &format!("{href}#koma-page")))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && url.path().strip_prefix("/comics/").is_some_and(|file| {
            !file.contains('/')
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
        if !comic_permalink(&url) {
            return Err("invalid_request");
        }
        url.set_fragment(None);
        let doc = document(url.as_str())?;
        url = doc
            .all("#comic img[src]")?
            .into_iter()
            .find_map(|img| {
                let src = img.attr("src").ok()?;
                let image = port_support::absolute(url.as_str(), &src).ok()?;
                let image = image_url(image.as_str()).ok()?;
                is_picture(&image).then_some(image)
            })
            .ok_or("chapter_unavailable")?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
