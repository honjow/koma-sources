use alloc::collections::BTreeMap;

const AUTHOR: &str = "Daniel Stori";
const PAGE_SIZE: usize = 9;
const RECENT_COVER_COUNT: usize = 10;
fn allowed_image_host(host: &str) -> bool {
    host == "turnoff.us"
}
fn comic_slug(s: &str) -> bool {
    valid_slug(s)
        && !matches!(
            s,
            "dont-share-a-pipe-with-cut-tshirt" | "sexrobot-2024" | "sex-robot-2" | "sex-robot"
        )
}
fn path_slug(path: &str) -> Option<&str> {
    path.strip_prefix("/geek/")?
        .strip_suffix('/')
        .filter(|s| comic_slug(s))
}
fn entry(slug: &str, title: &str, image: &str) -> Value {
    let mut x = item(&format!("to:{slug}"), title, image);
    x["url"] = json!(format!("{BASE}/geek/{slug}/"));
    x["authors"] = json!([AUTHOR]);
    x["status"] = json!("completed");
    x["tags"] = json!(["Programming", "Technology"]);
    x
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},
        {"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}))
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"order","scope":"search","type":"select",
        "name":label(r,"filter.order")?,"default":"newest",
        "options":[{"value":"newest","label":label(r,"sort.newest")?},
            {"value":"oldest","label":label(r,"sort.oldest")?},
            {"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        result["useSearchForFilters"] = json!(true);
    }
    Ok(result)
}
fn feed_tag<'a>(entry: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, rest) = entry.split_once(start)?;
    Some(rest.split_once(end)?.0.trim())
}

fn feed_url(value: &str) -> Option<Url> {
    let mut url = port_support::absolute(BASE, value).ok()?;
    // Jekyll publishes HTTP links in the feed even though the same assets support HTTPS.
    if !allowed_image_host(url.host_str()?) || url.port().is_some() {
        return None;
    }
    url.set_scheme("https").ok()?;
    image_url(url.as_str()).ok()
}

fn feed_covers() -> Result<BTreeMap<String, String>> {
    let feed = http(&format!("{BASE}/feed.xml"))?;
    let mut covers = BTreeMap::new();
    for item in feed.split("<item>").skip(1).take(RECENT_COVER_COUNT) {
        let Some((item, _)) = item.split_once("</item>") else {
            continue;
        };
        let Some(link) = feed_tag(item, "<link>", "</link>").and_then(feed_url) else {
            continue;
        };
        let Some(slug) = path_slug(link.path()) else {
            continue;
        };
        let Some(description) = feed_tag(item, "<description>", "</description>") else {
            continue;
        };
        let Some(html) = description
            .strip_prefix("<![CDATA[")
            .and_then(|body| body.strip_suffix("]]>"))
        else {
            continue;
        };
        let Ok(doc) = Node::parse(html) else { continue };
        let Some(image) = doc
            .all("img[src]")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|img| img.attr("src").ok().and_then(|src| feed_url(&src)))
            .find(is_image)
        else {
            continue;
        };
        covers
            .entry(slug.to_string())
            .or_insert_with(|| image.to_string());
    }
    Ok(covers)
}

fn index(preload_tenth_cover: bool) -> Result<Vec<Value>> {
    let doc = document(BASE)?;
    let mut titles = BTreeMap::new();
    for a in doc.all(".post-list a.post-link[href]")? {
        let href = a.attr("href")?;
        if let Some(slug) = path_slug(&href) {
            titles.insert(slug.to_string(), a.text()?);
        }
    }
    let mut order = None;
    for script in doc.all("script:not([src])")? {
        let Ok(text) = script.text() else { continue };
        if let Some((_, tail)) = text.split_once("var pages = ") {
            let (paths, _) = tail.split_once("];").ok_or("parse_error")?;
            order = Some(
                serde_json::from_str::<Vec<String>>(&format!("{paths}]"))
                    .map_err(|_| "parse_error")?,
            );
            break;
        }
    }
    let paths = order.ok_or("parse_error")?;
    let covers = feed_covers().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for (i, path) in paths.iter().enumerate() {
        let Some(slug) = path_slug(path) else {
            continue;
        };
        if !seen.insert(slug) {
            continue;
        }
        let title = if i == 0 {
            opt_text(&doc, "h1.post-title")
        } else {
            titles.remove(slug).unwrap_or_default()
        };
        let title = if title.is_empty() {
            slug.replace('-', " ")
        } else {
            title
        };
        let direct = (i == 0)
            .then(|| article_images(&doc).ok()?.into_iter().next())
            .flatten()
            .or_else(|| covers.get(slug).cloned())
            .or_else(|| {
                // A filtered-out RSS item can leave the tenth comic just outside the feed.
                // Resolve that one on the second latest page, only when RSS was available.
                (preload_tenth_cover && !covers.is_empty() && rows.len() + 1 == RECENT_COVER_COUNT)
                    .then(|| {
                        article_images(&article(slug).ok()?)
                            .ok()?
                            .into_iter()
                            .next()
                    })
                    .flatten()
            });
        let image = direct.unwrap_or_else(|| format!("{BASE}{path}#koma-cover"));
        rows.push(entry(slug, &title, &image));
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let (query, order) = if search {
        (
            v["args"]["query"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_lowercase(),
            v["args"]["filters"]["order"].as_str().unwrap_or("newest"),
        )
    } else {
        (
            "".into(),
            match v["args"]["listingId"].as_str().unwrap_or("latest") {
                "latest" => "newest",
                "archive" => "oldest",
                _ => return Err("invalid_request"),
            },
        )
    };
    if query.len() > 256 || !["oldest", "newest", "title"].contains(&order) {
        return Err("invalid_request");
    }
    let page = pg(v)?;
    let mut rows = index(!search && order == "newest" && page == 2)?;
    if !query.is_empty() {
        rows.retain(|x| {
            x["title"]
                .as_str()
                .is_some_and(|t| t.to_lowercase().contains(&query))
                || x["id"]
                    .as_str()
                    .is_some_and(|id| id[3..].replace('-', " ").contains(&query))
        });
    }
    match order {
        "oldest" => rows.reverse(),
        "title" => rows.sort_by_cached_key(|x| x["title"].as_str().unwrap_or("").to_lowercase()),
        _ => {}
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (start + PAGE_SIZE < rows.len()).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}
fn slug_id<'a>(v: &'a Value, field: &str, prefix: &str) -> Result<&'a str> {
    args_id(v, field)?
        .strip_prefix(prefix)
        .filter(|s| comic_slug(s))
        .ok_or("invalid_request")
}
fn is_image(u: &Url) -> bool {
    u.path().starts_with("/image/en/")
        && u.fragment().is_none()
        && matches!(
            u.path().rsplit('.').next(),
            Some("png" | "jpg" | "jpeg" | "webp" | "gif")
        )
}
fn article_images(doc: &Node) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut images = vec![];
    for img in doc.all("article.post-content img[src]")? {
        let url = img.attr("src")?;
        let Ok(url) = port_support::absolute(BASE, &url).and_then(|u| image_url(u.as_str())) else {
            continue;
        };
        if is_image(&url) && seen.insert(url.to_string()) {
            images.push(url.to_string());
        }
    }
    Ok(images)
}
fn article(slug: &str) -> Result<Node> {
    document(&format!("{BASE}/geek/{slug}/"))
}
fn details(v: &Value) -> Result<Value> {
    let slug = slug_id(v, "mangaId", "to:")?;
    let doc = article(slug)?;
    let title = doc.require("h1.post-title")?.text()?;
    let image = article_images(&doc)?.into_iter().next().unwrap_or_default();
    let mut row = entry(slug, &title, &image);
    let caption = opt_text(&doc, "article.post-content");
    row["description"] = json!(if caption.is_empty() {
        format!("{title}\n\n{DESCRIPTION}")
    } else {
        caption
    });
    Ok(row)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let slug = slug_id(v, "mangaId", "to:")?;
    let title = article(slug)?.require("h1.post-title")?.text()?;
    let rows = if pg(v)? == 1 {
        vec![C {
            id: format!("to-ch:{slug}"),
            title,
            url: format!("{BASE}/geek/{slug}/"),
            order: 0,
            locked: false,
        }]
    } else {
        vec![]
    };
    Ok((rows, None))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let slug = slug_id(v, "chapterId", "to-ch:")?;
    let chapter = args_id(v, "chapterId")?;
    Ok(article_images(&article(slug)?)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, i, u))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-cover") && url.query().is_none() {
        let slug = path_slug(url.path()).ok_or("invalid_request")?;
        let image = article_images(&article(slug)?)?
            .into_iter()
            .next()
            .ok_or("chapter_unavailable")?;
        url = image_url(&image)?;
    }
    if !is_image(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
