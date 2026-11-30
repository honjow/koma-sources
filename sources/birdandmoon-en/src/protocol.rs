const HOST: &str = "rosemarymosco.com";
const PATH_PREFIX: &str = "/comics/bird-and-moon/";
const PATH_TAIL: &str = "";
const ARCHIVE: &str = "https://rosemarymosco.com/comics/bird-and-moon/all";
const ARCHIVE_CARDS: &str = "a[href^='/comics/bird-and-moon/']";
const READER_IMAGES: &str = "img[class*='ComicContent_comicImage'][src]";
const SUMMARY: &str = "[class*='ComicContent_description']";
const AUTHOR: &str = "Rosemary Mosco";
const TAGS: &[&str] = &["Nature", "Science"];
const WORK_PREFIX: &str = "bm:";
const CHAPTER_PREFIX: &str = "bm-ch:";

fn is_picture(u: &Url) -> bool {
    if u.path() != "/_next/image" {
        return false;
    }
    // The official renderer supplies this image route. Restrict its upstream
    // query to the author's comic bucket instead of accepting arbitrary targets.
    let mut upstream = None;
    for (k, v) in u.query_pairs() {
        match k.as_ref() {
            "url" if upstream.is_none() => upstream = Url::parse(&v).ok(),
            "w" | "q" if v.bytes().all(|b| b.is_ascii_digit()) => {}
            _ => return false,
        }
    }
    upstream.is_some_and(|src| {
        src.scheme() == "https"
            && src.host_str() == Some("rmosco.nyc3.digitaloceanspaces.com")
            && src.port().is_none()
            && src.username().is_empty()
            && src.password().is_none()
            && src.path().starts_with("/stage/comics/")
            && matches!(
                src.path().rsplit('.').next(),
                Some("jpg" | "jpeg" | "png" | "webp" | "gif")
            )
    })
}
const PAGE_SIZE: usize = 18;

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn key(path: &str) -> Option<&str> {
    let slug = path.strip_prefix(PATH_PREFIX)?.trim_end_matches('/');
    valid_slug(slug).then_some(slug)
}

fn article_url(slug: &str) -> String {
    format!("{BASE}{PATH_PREFIX}{slug}{PATH_TAIL}")
}

fn picture(s: &str) -> Option<Url> {
    let absolute = port_support::absolute(BASE, s).ok()?;
    let u = image_url(absolute.as_str()).ok()?;
    if u.fragment().is_some() || !is_picture(&u) {
        return None;
    }
    Some(u)
}

fn work(slug: &str, title: &str, image: &str) -> Value {
    let mut row = item(&format!("{WORK_PREFIX}{slug}"), title, image);
    row["url"] = json!(article_url(slug));
    row["authors"] = json!([AUTHOR]);
    row["tags"] = json!(TAGS);
    row["status"] = json!("completed");
    row
}

fn index() -> Result<Vec<Value>> {
    let doc = document(ARCHIVE)?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for a in doc.all(ARCHIVE_CARDS)? {
        let Ok(href) = a.attr("href") else { continue };
        let Ok(u) = port_support::absolute(BASE, &href) else {
            continue;
        };
        if u.host_str() != Some(HOST) {
            continue;
        }
        let Some(slug) = key(u.path()) else { continue };
        let title = a.text()?;
        let Some(thumb) = a
            .one("img[src]")
            .and_then(|img| img.attr("src").ok())
            .and_then(|src| picture(&src))
        else {
            continue;
        };
        if !title.is_empty() && seen.insert(slug.to_string()) {
            rows.push(work(slug, &title, thumb.as_str()));
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},
        {"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut value = json!({"filters":[{"id":"order","scope":"search","type":"select",
        "name":label(r,"filter.order")?,"default":"newest",
        "options":[{"value":"newest","label":label(r,"sort.newest")?},
            {"value":"oldest","label":label(r,"sort.oldest")?},
            {"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        value["useSearchForFilters"] = json!(true);
    }
    Ok(value)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let (query, order) = if search {
        (
            args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            args["filters"]["order"].as_str().unwrap_or("newest"),
        )
    } else {
        (
            String::new(),
            match args["listingId"].as_str().unwrap_or("latest") {
                "latest" => "newest",
                "archive" => "oldest",
                _ => return Err("invalid_request"),
            },
        )
    };
    if query.len() > 256 || !["newest", "oldest", "title"].contains(&order) {
        return Err("invalid_request");
    }
    let page = pg(v)?;
    let mut rows = index()?;
    if !query.is_empty() {
        rows.retain(|row| {
            row["title"]
                .as_str()
                .is_some_and(|t| t.to_lowercase().contains(&query))
        });
    }
    if order == "oldest" {
        rows.reverse();
    } else if order == "title" {
        rows.sort_by_cached_key(|row| row["title"].as_str().unwrap_or("").to_lowercase());
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (start + PAGE_SIZE < rows.len()).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn id_key<'a>(v: &'a Value, field: &str, prefix: &str) -> Result<&'a str> {
    args_id(v, field)?
        .strip_prefix(prefix)
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")
}

fn article_images(doc: &Node) -> Result<Vec<Url>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for img in doc.all(READER_IMAGES)? {
        let Some(src) = img.attr("src").ok().and_then(|s| picture(&s)) else {
            continue;
        };
        if seen.insert(src.to_string()) {
            out.push(src);
        }
    }
    Ok(out)
}

fn details(v: &Value) -> Result<Value> {
    let slug = id_key(v, "mangaId", WORK_PREFIX)?;
    let doc = document(&article_url(slug))?;
    let title = doc.require("h1")?.text()?;
    let images = article_images(&doc)?;
    let Some(image) = images.first() else {
        return Err("not_found");
    };
    let mut row = work(slug, &title, image.as_str());
    let summary = opt_text(&doc, SUMMARY);
    row["description"] = json!(if summary.is_empty() {
        DESCRIPTION.into()
    } else {
        summary
    });
    Ok(row)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let slug = id_key(v, "mangaId", WORK_PREFIX)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let url = article_url(slug);
    let title = document(&url)?.require("h1")?.text()?;
    Ok((
        vec![C {
            id: format!("{CHAPTER_PREFIX}{slug}"),
            title,
            url,
            order: 0,
            locked: false,
        }],
        None,
    ))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let slug = id_key(v, "chapterId", CHAPTER_PREFIX)?;
    let chapter = args_id(v, "chapterId")?;
    let doc = document(&article_url(slug))?;
    Ok(article_images(&doc)?
        .iter()
        .enumerate()
        .map(|(i, img)| page_value(chapter, i, img.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
