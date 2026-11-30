const WORK: &str = "sc:main";
const AUTHOR: &str = "Mac Smith";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Fantasy", "Animals", "Adventure"];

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
            {"value":"unknown","label":label(r,"status.unknown")?},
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
    if query.len() > 256 || !["", "unknown", "completed"].contains(&status) {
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

const ARCHIVE: &str = "https://www.scurrycomic.com/scurryoriginalhome";

fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

const SITE: &str = "www.scurrycomic.com";
const CDN: &str = "images.squarespace-cdn.com";
const SITE_IMAGES: &str = "/content/v1/569c45c305f8e2b24da78673/";
const COMIC_ARCHIVE: &str = "https://www.scurrycomic.com/scurry-comic/2016/1/17/comic-01-00";
const COVER: &str = "https://images.squarespace-cdn.com/content/v1/569c45c305f8e2b24da78673/08f47797-16ed-48fa-b7fa-78826fad4069/cover00sitelink.png?format=750w";
const PREFIX: &str = "sc-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == CDN
}

fn post_key(path: &str) -> Option<&str> {
    let path = path.strip_prefix("/scurry-comic/")?;
    let mut fields = path.split('/');
    let year = fields.next()?.parse::<u16>().ok()?;
    let month = fields.next()?.parse::<u8>().ok()?;
    let day = fields.next()?.parse::<u8>().ok()?;
    let slug = fields.next()?;
    ((2016..=2020).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && !slug.is_empty()
        && slug.len() < 100
        && slug
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
        && fields.next().is_none())
    .then_some(path)
}

fn chapter_number(title: &str) -> Option<u8> {
    title
        .strip_prefix("chapter ")?
        .parse()
        .ok()
        .filter(|n| (1..=10).contains(n))
}

fn original_post(title: &str) -> bool {
    let title = title.to_ascii_lowercase();
    if let Some(episode) = title
        .strip_prefix("scurry episode ")
        .and_then(|s| s.strip_suffix(" start"))
    {
        return episode.parse::<u8>().is_ok_and(|n| (1..=10).contains(&n));
    }
    let Some(page) = title
        .strip_prefix("scurry page ")
        .or_else(|| title.strip_prefix("scurry pg."))
    else {
        return false;
    };
    let valid = |s: &str| {
        s.trim()
            .parse::<u16>()
            .is_ok_and(|n| (1..=282).contains(&n))
    };
    page.split_once(" and ")
        .map_or_else(|| valid(page), |(a, b)| valid(a) && valid(b))
}

fn article(key: &str) -> String {
    format!("{BASE}/scurry-comic/{key}")
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let doc = document(COMIC_ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for row in doc.all("a.archive-item-link[href]")? {
        let title = row.text()?;
        if !original_post(&title) {
            continue;
        }
        let url = port_support::absolute(COMIC_ARCHIVE, &row.attr("href")?)?;
        if url.host_str() != Some(SITE) || url.port().is_some() || url.query().is_some() {
            continue;
        }
        let Some(key) = post_key(url.path()) else {
            continue;
        };
        if seen.insert(key.to_string()) {
            rows.push(C {
                id: format!("{PREFIX}{key}"),
                title,
                url: article(key),
                order: 0,
                locked: false,
            });
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    rows.reverse();
    for (index, row) in rows.iter_mut().enumerate() {
        row.order = index;
    }
    chapter_rows(v, rows)
}

fn is_picture(url: &Url) -> bool {
    url.fragment().is_none()
        && (url.query().is_none() || url.as_str() == COVER)
        && url.path().strip_prefix(SITE_IMAGES).is_some_and(|path| {
            path.split_once('/').is_some_and(|(folder, file)| {
                !folder.is_empty()
                    && !file.contains('/')
                    && file.rsplit_once('.').is_some_and(|(_, ext)| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "jpg" | "jpeg" | "png" | "webp" | "gif"
                        )
                    })
            })
        })
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id.strip_prefix(PREFIX).ok_or("invalid_request")?;
    let url = article(key);
    let url = Url::parse(&url).map_err(|_| "invalid_request")?;
    if post_key(url.path()) != Some(key) || url.query().is_some() || url.fragment().is_some() {
        return Err("invalid_request");
    }
    // Treat the official post as the reading unit. Some posts include multiple
    // images, so deriving one logical URL per archive entry would drop pages.
    let data: Value =
        serde_json::from_str(&http(&format!("{url}?format=json"))?).map_err(|_| "parse_error")?;
    let post = &data["item"];
    if post["fullUrl"].as_str() != Some(url.path())
        || !post["title"].as_str().is_some_and(original_post)
        || !post["categories"].as_array().is_some_and(|xs| {
            xs.iter().any(|x| {
                x.as_str()
                    .and_then(|s| chapter_number(&s.to_ascii_lowercase()))
                    .is_some()
            })
        })
    {
        return Err("chapter_unavailable");
    }
    let doc = Node::parse(post["body"].as_str().ok_or("parse_error")?)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for im in doc.all("img[data-image]")? {
        let Ok(url) = image_url(&im.attr("data-image")?) else {
            continue;
        };
        if is_picture(&url) && seen.insert(url.to_string()) {
            pages.push(page_value(id, pages.len(), url.as_str()));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
