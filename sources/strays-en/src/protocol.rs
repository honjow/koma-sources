const WORK: &str = "strays:main";
const HOST: &str = "www.straysonline.com";
const CHAPTER: &str = "strays-chapter:";
const ARCHIVE: &str = "https://www.straysonline.com/chapters/archives/";
const COVER: &str =
    "https://www.straysonline.com/wp-content/uploads/2020/02/2007-11-12-volume-1.jpg";
const STATUS: &str = "completed";
const AUTHORS: &[&str] = &["Samantha Whitten", "Stacey Pefferkorn"];
const TAGS: &[&str] = &["Fantasy", "Adventure", "Action"];
const KEYWORDS: &[&str] = &["Meela", "Feral", "Meoley"];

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

const API: &str = "/wp-json/wp/v2/";

fn api(path: &str) -> Result<Value> {
    let body = http(&format!("{BASE}{API}{path}"))?;
    serde_json::from_str(&body).map_err(|_| "parse_error")
}

fn chapter_term(title: &str) -> bool {
    title.starts_with("Volume ") || title.starts_with("Chapter ") || title == "Epilogue"
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let archive = document(ARCHIVE)?;
    let terms = api("chapters?per_page=100&_fields=id,name,count")?;
    let terms = terms.as_array().ok_or("parse_error")?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    // Publisher tiles interleave volume covers and chapters. WP taxonomy
    // labels are alphabetical and cannot define the reader's chapter order.
    for link in archive.all(".chapter-thumbnail > a[href]")? {
        let title = link.text()?;
        if !chapter_term(&title) {
            continue;
        }
        let url = site_url(&link.attr("href")?)?;
        let Some(key) = url
            .path()
            .strip_prefix("/comic/")
            .and_then(|s| s.strip_suffix('/'))
        else {
            return Err("parse_error");
        };
        if !slug(key) {
            return Err("parse_error");
        }
        let term = terms
            .iter()
            .find(|t| t["name"].as_str() == Some(title.as_str()))
            .and_then(|t| t["id"].as_u64())
            .ok_or("parse_error")?;
        if seen.insert(term) {
            rows.push(C {
                id: format!("{CHAPTER}{term}"),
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
    let term = id
        .strip_prefix(CHAPTER)
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|n| *n != 0)
        .ok_or("invalid_request")?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for offset in (0..1000).step_by(100) {
        let rows = api(&format!("comic?chapters={term}&per_page=100&offset={offset}&order=asc&orderby=date&_fields=slug,content,chapters"))?;
        let rows = rows.as_array().ok_or("parse_error")?;
        for post in rows {
            let key = post["slug"]
                .as_str()
                .filter(|s| slug(s))
                .ok_or("parse_error")?;
            // The chapter XV feed also includes two announcements. The
            // illustrated closing letter belongs to the Epilogue and stays.
            if matches!(key, "ending-qa" | "books-available-epilogue-soon")
                || !seen.insert(key.to_string())
            {
                continue;
            }
            if !post["chapters"]
                .as_array()
                .is_some_and(|terms| terms.iter().any(|t| t.as_u64() == Some(u64::from(term))))
            {
                return Err("parse_error");
            }
            let article = Node::parse(post["content"]["rendered"].as_str().ok_or("parse_error")?)?;
            let images = article.all("img[src]")?;
            // The third volume's official cover has no attachment CSS
            // class. The public body contains one original image per post.
            let [img] = images.as_slice() else {
                return Err("chapter_unavailable");
            };
            let url = site_url(&img.attr("src")?)?;
            if !is_picture(&url) {
                return Err("parse_error");
            }
            pages.push(page_value(id, key, pages.len(), url.as_str()));
        }
        if rows.len() < 100 {
            return Ok(pages);
        }
    }
    Err("result_too_large")
}

fn image_request(v: &Value) -> Result<Value> {
    direct_image(&image_url(args_id(v, "url")?)?)
}
