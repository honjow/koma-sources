const WORK: &str = "sakana:main";
const AUTHOR: &str = "Mad Rupert";
const STATUS: &str = "hiatus";
const TAGS: &[&str] = &["Romantic Comedy", "Slice of Life"];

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

const ARCHIVE: &str = "https://www.sakana-comic.com/comic/archive";
const COVER: &str =
    "https://www.sakana-comic.com/comics/1476991734-SAKANA%20VOLUME%201%20COVER--FINAL.jpg";
const HOST: &str = "www.sakana-comic.com";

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

fn is_picture_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpeg" | "jpg" | "png" | "webp" | "gif"
        )
    })
}

const CHAPTER: &str = "sakana-ch:";

fn story_marker(title: &str) -> bool {
    title
        .strip_prefix("Chapter ")
        .or_else(|| title.strip_prefix("Volume "))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn story_header(slug: &str) -> bool {
    matches!(slug, "title-page-vol-1" | "volume-2" | "sakana-volume-3")
        || slug
            .strip_prefix("chapter-")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn story_page(slug: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (stem, suffix) = slug.split_once('-').unwrap_or((slug, ""));
    // The archive keeps edition slugs, temporary file names and two-page strips.
    (3..=6).contains(&stem.len())
        && digits(stem)
        && (suffix.is_empty() || suffix == "temp" || digits(suffix))
}
fn key(url: &Url) -> Option<&str> {
    let slug = url.path().strip_prefix("/comic/")?;
    (!slug.is_empty()
        && slug.len() <= 160
        && slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && url.query().is_none())
    .then_some(slug)
}

fn comic_url(slug: &str) -> String {
    format!("{BASE}/comic/{slug}")
}

fn markers(doc: &Node) -> Result<Vec<(String, String)>> {
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for link in doc.all(".cc-storyline-header a[href]")? {
        let title = link.text()?;
        if !story_marker(&title) {
            continue;
        }
        let url = site_url(&link.attr("href")?)?;
        let slug = key(&url).ok_or("parse_error")?.to_string();
        if seen.insert(slug.clone()) {
            rows.push((slug, title));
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
    // The provider's numbered story sections are published in reading order.
    chapter_rows(
        v,
        markers(&doc)?
            .into_iter()
            .enumerate()
            .map(|(i, (slug, title))| C {
                id: format!("{CHAPTER}{slug}"),
                title,
                url: comic_url(&slug),
                order: i + 1,
            })
            .collect(),
    )
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let start = id.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let archive = document(ARCHIVE)?;
    let sections = markers(&archive)?;
    let i = sections
        .iter()
        .position(|(slug, _)| slug == start)
        .ok_or("chapter_unavailable")?;
    let stop = sections.get(i + 1).map(|(slug, _)| slug.as_str());
    let select = archive.require("select[name='comic']")?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    let mut entered = false;
    let mut ended = false;
    for option in select.all("option")? {
        let path = option.attr("value")?;
        if !path.starts_with("comic/") {
            continue;
        }
        let url = site_url(&path)?;
        let Some(slug) = key(&url) else {
            continue;
        };
        if slug == start {
            entered = true;
        }
        if !entered {
            continue;
        }
        if Some(slug) == stop {
            ended = true;
            break;
        }
        if (slug == start || story_page(slug)) && seen.insert(slug.to_string()) {
            pages.push(page_value(
                id,
                slug,
                pages.len(),
                &format!("{url}#koma-page"),
            ));
        }
    }
    if pages.is_empty() || (stop.is_some() && !ended) {
        return Err("parse_error");
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if u.fragment() == Some("koma-page") {
        let slug = key(&u).ok_or("invalid_request")?;
        if !story_page(slug) && !story_header(slug) {
            return Err("invalid_request");
        }
        u.set_fragment(None);
        let doc = document(u.as_str())?;
        let src = doc.require("#cc-comicbody img#cc-comic")?.attr("src")?;
        u = site_url(&src)?;
    }
    if u.fragment().is_some()
        || u.query().is_some()
        || !u
            .path()
            .strip_prefix("/comics/")
            .is_some_and(|p| !p.contains('/'))
        || !is_picture_path(u.path())
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
