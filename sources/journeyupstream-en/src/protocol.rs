const WORK: &str = "ju:main";
const AUTHOR: &str = "Minna Sundberg";
const STATUS: &str = "ongoing";
const TAGS: &[&str] = &["Adventure", "Christian allegory"];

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

const ARCHIVE: &str = "https://www.journeyupstreamcomic.com/";
const COVER: &str = "https://www.journeyupstreamcomic.com/artwork_images/small-first-illustration-for-journey-upstream.jpg";
const HOST: &str = "www.journeyupstreamcomic.com";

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

const CHAPTER: &str = "ju-post:";
const POST_PREFIX: &str = "comicreader.php/?postnum=";

fn post_url(post: usize) -> String {
    format!("{BASE}/{POST_PREFIX}{post}")
}

fn chapters(v: &Value, request: &[u8]) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let doc = document(ARCHIVE)?;
    let mut latest = None;
    for link in doc.all("a[href^='comicreader.php/?postnum=']")? {
        if link.one("img.newupdateImage").is_some() {
            latest = link
                .attr("href")?
                .strip_prefix(POST_PREFIX)
                .and_then(number);
            break;
        }
    }
    // The public reader numbers batches consecutively from 1. Discover the
    // upper bound from the public homepage, outside the donor preview.
    let latest = latest.ok_or("parse_error")?;
    let update = label(request, "chapter.update")?;
    chapter_rows(
        v,
        (1..=latest)
            .map(|post| C {
                id: format!("{CHAPTER}{post}"),
                title: format!("{update} {post}"),
                url: post_url(post),
                order: post,
            })
            .collect(),
    )
}

fn page_image(url: &Url) -> bool {
    url.fragment().is_none()
        && url.query().is_none()
        && url
            .path()
            .strip_prefix("/comic/comicpages/")
            .is_some_and(|s| !s.contains('/'))
        && is_picture_path(url.path())
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let post = id
        .strip_prefix(CHAPTER)
        .and_then(number)
        .ok_or("invalid_request")?;
    let doc = document(&post_url(post))?;
    let mut seen = BTreeSet::new();
    let mut pages = vec![];
    for node in doc.require("#comicContainerDiv")?.all("img.comicPage")? {
        let url = site_url(&node.attr("src")?)?;
        if page_image(&url) && seen.insert(url.to_string()) {
            pages.push(page_value(id, pages.len(), url.as_str()));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if url.as_str() != COVER && !page_image(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
