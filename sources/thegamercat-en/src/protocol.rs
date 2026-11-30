const WORK: &str = "thegamercat:main";
const HOST: &str = "thegamercat.com";
const CHAPTER: &str = "thegamercat-chapter:";
const IMAGE_CHAPTER: &str = "thegamercat-img:";
const UPLOADS: &str = "/wp-content/uploads/";
const ARCHIVE: &str = "https://thegamercat.com/archives/";
const COVER: &str = "https://thegamercat.com/wp-content/uploads/2021/06/the-gamercats.jpg";
const STATUS: &str = "hiatus";
const AUTHORS: &[&str] = &["Samantha Whitten"];
const TAGS: &[&str] = &["Comedy", "Video Games", "Slice of Life"];
const KEYWORDS: &[&str] = &["Glitch", "Nano", "Samantha Whitten"];

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site_url(path: &str) -> Result<Url> {
    image_url(port_support::absolute(BASE, path)?.as_str())
}

fn is_picture(url: &Url) -> bool {
    url.path().starts_with(UPLOADS)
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
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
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

const API: &str = "/wp-json/wp/v2/comic";

fn api(path: &str) -> Result<Value> {
    let body = http(&format!("{BASE}{API}{path}"))?;
    serde_json::from_str(&body).map_err(|_| "parse_error")
}

fn content_images(html: &str) -> Result<Vec<Url>> {
    let body = Node::parse(html)?;
    let mut images = vec![];
    for img in body.all("img[src]")? {
        let Ok(url) = site_url(&img.attr("src")?) else {
            continue;
        };
        if is_picture(&url) {
            images.push(url);
        }
    }
    Ok(images)
}

fn safe_image_path(path: &str) -> bool {
    !path.contains("..")
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
}

fn image_path(url: &Url) -> Option<&str> {
    let path = url.path().strip_prefix(UPLOADS)?;
    (url.query().is_none() && is_picture(url) && safe_image_path(path)).then_some(path)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    // The listing numbers every public strip. Three legacy strips have no
    // Comics taxonomy tag, so use the complete official comic post type.
    for offset in (0..3000).step_by(100) {
        let posts = api(&format!(
            "?per_page=100&offset={offset}&order=asc&orderby=date&_fields=id,slug,title,content"
        ))?;
        let posts = posts.as_array().ok_or("parse_error")?;
        for post in posts {
            let key = post["slug"]
                .as_str()
                .filter(|s| slug(s))
                .ok_or("parse_error")?;
            let id = post["id"]
                .as_u64()
                .and_then(|id| u32::try_from(id).ok())
                .filter(|id| *id != 0)
                .ok_or("parse_error")?;
            if !seen.insert(id) {
                continue;
            }
            let title =
                Node::parse(post["title"]["rendered"].as_str().ok_or("parse_error")?)?.text()?;
            // Carry the one published image in the catalog. Reader prefetch
            // and chapter transitions can use it without querying WordPress.
            let images = post["content"]["rendered"]
                .as_str()
                .and_then(|html| content_images(html).ok());
            let rel = match images.as_deref() {
                Some([url]) => image_path(url),
                _ => None,
            };
            rows.push(C {
                id: match rel {
                    Some(path) => format!("{IMAGE_CHAPTER}{id}:{path}"),
                    None => format!("{CHAPTER}{id}"),
                },
                title: if title.is_empty() {
                    key.to_string()
                } else {
                    title
                },
                url: format!("{BASE}/comic/{key}/"),
                order: rows.len() + 1,
            });
        }
        if posts.len() < 100 {
            if rows.is_empty() {
                return Err("parse_error");
            }
            return order_chapters(v, rows);
        }
    }
    Err("result_too_large")
}

fn post_id(id: &str) -> Result<u32> {
    if !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("invalid_request");
    }
    id.parse::<u32>()
        .ok()
        .filter(|n| *n != 0)
        .ok_or("invalid_request")
}

fn reader(id: &str) -> Result<Vec<Value>> {
    if let Some(encoded) = id.strip_prefix(IMAGE_CHAPTER) {
        let (id, rel) = encoded.split_once(':').ok_or("invalid_request")?;
        let number = post_id(id)?;
        if !safe_image_path(rel) {
            return Err("invalid_request");
        }
        let url = site_url(&format!("{UPLOADS}{rel}"))?;
        if image_path(&url) != Some(rel) {
            return Err("invalid_request");
        }
        // Keep the first page identity the same for the legacy chapter ID.
        return Ok(vec![page_value(
            &format!("{CHAPTER}{number}"),
            "1",
            0,
            url.as_str(),
        )]);
    }
    let number = post_id(id.strip_prefix(CHAPTER).ok_or("invalid_request")?)?;
    let post = api(&format!("/{number}?_fields=id,content"))?;
    if post["id"].as_u64() != Some(u64::from(number)) {
        return Err("parse_error");
    }
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for url in content_images(post["content"]["rendered"].as_str().ok_or("parse_error")?)? {
        if seen.insert(url.to_string()) {
            pages.push(page_value(
                id,
                &(pages.len() + 1).to_string(),
                pages.len(),
                url.as_str(),
            ));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    direct_image(&image_url(args_id(v, "url")?)?)
}
