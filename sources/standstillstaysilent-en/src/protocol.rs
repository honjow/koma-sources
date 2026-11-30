const WORK: &str = "ssss:main";
const AUTHOR: &str = "Minna Sundberg";
const STATUS: &str = "completed";
const TAGS: &[&str] = &["Nordic mythology", "Horror", "Adventure"];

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

const ARCHIVE: &str = "https://www.sssscomic.com/?id=archive";
const COVER: &str = "https://www.sssscomic.com/comicpages/1.jpg";
const HOST: &str = "www.sssscomic.com";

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

const CHAPTER: &str = "ssss-ch:";
const ADVENTURES: [(&str, &str, &str); 2] = [
    ("#adv1Div", "/comic.php", "/comicpages/"),
    ("#adv2Div", "/comic2.php", "/adv2_comicpages/"),
];

fn archive_page(link: &Node, route: &str) -> Option<(usize, Url)> {
    let url = site_url(&link.attr("href").ok()?).ok()?;
    if url.path() != route || url.fragment().is_some() {
        return None;
    }
    let page = number(url.query()?.strip_prefix("page=")?)?;
    Some((page, url))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let archive = document(ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for (story, (selector, route, _)) in ADVENTURES.iter().enumerate() {
        for chapter in archive.require(selector)?.all(".archivediv")? {
            let Some(head) = chapter.one("h2") else {
                continue;
            };
            if let Some((page, url)) = chapter
                .all("a[href]")?
                .iter()
                .find_map(|a| archive_page(a, route))
            {
                let id = format!("{CHAPTER}{}:{page}", story + 1);
                if seen.insert(id.clone()) {
                    rows.push(C {
                        id,
                        title: format!("{} · {}", story + 1, head.text()?),
                        url: url.to_string(),
                        order: rows.len() + 1,
                    });
                }
            }
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    chapter_rows(v, rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (story, start) = id
        .strip_prefix(CHAPTER)
        .and_then(|id| id.split_once(':'))
        .ok_or("invalid_request")?;
    let (selector, route, _) = number(story)
        .and_then(|n| ADVENTURES.get(n - 1))
        .ok_or("invalid_request")?;
    let start = number(start).ok_or("invalid_request")?;
    let archive = document(ARCHIVE)?;
    for chapter in archive.require(selector)?.all(".archivediv")? {
        if chapter.one("h2").is_none() {
            continue;
        }
        let links: Vec<_> = chapter
            .all("a[href]")?
            .iter()
            .filter_map(|a| archive_page(a, route))
            .collect();
        if links.first().is_none_or(|(number, _)| *number != start) {
            continue;
        }
        let mut seen = BTreeSet::new();
        let mut pages = vec![];
        for (page, mut url) in links {
            if seen.insert(page) {
                url.set_fragment(Some("koma-page"));
                pages.push(page_value(id, pages.len(), url.as_str()));
            }
        }
        return Ok(pages);
    }
    Err("chapter_unavailable")
}

fn comic_image(url: &Url, prefix: &str) -> bool {
    url.fragment().is_none()
        && url.query().is_none()
        && url
            .path()
            .strip_prefix(prefix)
            .is_some_and(|s| !s.contains('/'))
        && is_picture_path(url.path())
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    let expected = if url.fragment() == Some("koma-page") {
        let (_, _, image_path) = ADVENTURES
            .iter()
            .find(|(_, route, _)| *route == url.path())
            .ok_or("invalid_request")?;
        if url
            .query()
            .and_then(|q| q.strip_prefix("page="))
            .and_then(number)
            .is_none()
        {
            return Err("invalid_request");
        }
        url.set_fragment(None);
        let doc = document(url.as_str())?;
        let img = doc.require("img.comicnormal")?.attr("src")?;
        url = site_url(img.trim())?;
        Some(*image_path)
    } else {
        None
    };
    if !expected.map_or_else(
        || {
            ADVENTURES
                .iter()
                .any(|(_, _, prefix)| comic_image(&url, prefix))
        },
        |prefix| comic_image(&url, prefix),
    ) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
