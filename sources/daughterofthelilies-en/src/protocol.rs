const WORK: &str = "daughterofthelilies:main";
const HOST: &str = "www.daughterofthelilies.com";
const CHAPTER: &str = "daughterofthelilies-chapter:";
const ARCHIVE: &str = "https://www.daughterofthelilies.com/chapter/book-i-a-girl-with-no-face/";
const COVER: &str = "https://www.daughterofthelilies.com/wp-content/uploads/2025/08/1603216074-00-00-20250812-173701.webp";
const STATUS: &str = "hiatus";
const AUTHORS: &[&str] = &["Meg Syverud", "Jessica “Yoko” Weaver"];
const TAGS: &[&str] = &["Fantasy", "Adventure", "Found Family"];
const KEYWORDS: &[&str] = &["Thistle", "Orrig"];

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site_url(path: &str) -> Result<Url> {
    image_url(port_support::absolute(BASE, path)?.as_str())
}

fn is_picture(url: &Url) -> bool {
    url.path().starts_with("/wp-content/uploads/")
        && url.fragment().is_none()
        && matches!(
            url.path().rsplit('.').next(),
            Some("jpg" | "jpeg" | "png" | "webp" | "gif")
        )
}

fn order_chapters(v: &Value, mut rows: Vec<C>) -> Result<Vec<C>> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok(rows)
}

fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 160
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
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

fn story_section(key: &str) -> bool {
    slug(key)
        && (key.starts_with("book-i-")
            || key.starts_with("book-ii-")
            || key.strip_prefix("chapter-").is_some_and(|number| {
                number
                    .split('-')
                    .next()
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            }))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for link in doc.all("#chapters-nav a[href]")? {
        let url = site_url(&link.attr("href")?)?;
        let Some(key) = url
            .path()
            .strip_prefix("/chapter/")
            .and_then(|p| p.strip_suffix('/'))
        else {
            continue;
        };
        if story_section(key) && seen.insert(key.to_string()) {
            rows.push(C {
                id: format!("{CHAPTER}{key}"),
                title: link.text()?,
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

fn comic_key(url: &Url) -> Option<&str> {
    let key = url.path().strip_prefix("/comic/")?.strip_suffix('/')?;
    (slug(key) && url.query().is_none()).then_some(key)
}

fn story_page(key: &str) -> bool {
    if matches!(
        key,
        "part-1-a-girl-with-no-face"
            | "part-2-the-road-and-all-its-perils"
            | "book-i-epilogue"
            | "end-of-book-i"
            | "content-warning"
            | "ch9-pg25"
    ) {
        return true;
    }
    if key.starts_with("chapter-") {
        return story_section(key);
    }
    // A numbered page can have a duplicate-slug suffix or an epilogue marker.
    let (stem, tail) = key.split_once('-').unwrap_or((key, ""));
    let number = stem
        .strip_prefix('e')
        .unwrap_or(stem)
        .trim_end_matches(['c', 'e']);
    (2..=6).contains(&number.len())
        && number.bytes().all(|b| b.is_ascii_digit())
        && tail.bytes().all(|b| b.is_ascii_digit())
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let key = id
        .strip_prefix(CHAPTER)
        .filter(|s| story_section(s))
        .ok_or("invalid_request")?;
    let path = format!("/chapter/{key}/");
    let mut url = site_url(&path)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    // The themed archive has a manual order. REST publication order changes
    // the relative order of 504-2 and 504c, so follow the themed next link.
    for page in 1..=20 {
        let doc = document(url.as_str())?;
        let links = doc.all("#comic-grid .comic-thumbnail-wrapper > a[href]")?;
        if links.is_empty() {
            return Err("chapter_unavailable");
        }
        for link in links {
            let link = site_url(&link.attr("href")?)?;
            let Some(comic) = comic_key(&link) else {
                continue;
            };
            if story_page(comic) && seen.insert(comic.to_string()) {
                pages.push(page_value(id, comic, pages.len(), link.as_str()));
            }
        }
        let Some(next) = doc.one("nav.pagination a.next[href]") else {
            return Ok(pages);
        };
        let next = site_url(&next.attr("href")?)?;
        let query = format!("comics_paged={}", page + 1);
        if next.path() != path || next.query() != Some(&query) || next.fragment().is_some() {
            return Err("parse_error");
        }
        url = next;
    }
    Err("result_too_large")
}

fn image_request(v: &Value) -> Result<Value> {
    let route = image_url(args_id(v, "url")?)?;
    if is_picture(&route) {
        return direct_image(&route);
    }
    let key = comic_key(&route)
        .filter(|s| story_page(s))
        .ok_or("invalid_request")?;
    if route.fragment().is_some()
        || args_id(v, "pageId")?.rsplit_once(':').map(|(_, k)| k) != Some(key)
    {
        return Err("invalid_request");
    }
    let page = document(route.as_str())?;
    let images = page.all("#one-comic-option #spliced-comic .default-lang img")?;
    let [image] = images.as_slice() else {
        return Err("chapter_unavailable");
    };
    let url = site_url(&image.attr("src")?)?;
    direct_image(&url)
}
