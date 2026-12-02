const ARCHIVE: &str = "/gravure/news/photo/";
const ARTICLE: &str = "/gravure/news/";

fn allowed_image_host(host: &str) -> bool {
    host == "wpb.shueisha.co.jp"
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(BASE, raw)?.as_str())?;
    let mut segments = url.path().split('/');
    let scoped = segments.next() == Some("")
        && segments.next() == Some("gravure")
        && segments.next() == Some("news")
        && segments
            .next()
            .is_some_and(|year| year.len() == 4 && year.bytes().all(|x| x.is_ascii_digit()))
        && matches!(segments.next(), Some("images" | "assets_c"));
    if !scoped || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn photo_key(id: &str) -> Result<&str> {
    let valid = id.split_once('-').is_some_and(|(date, post)| {
        date.len() == 8
            && date.bytes().all(|b| b.is_ascii_digit())
            && (1..=12).contains(&post.len())
            && post.bytes().all(|b| b.is_ascii_digit())
    });
    if !valid {
        return Err("invalid_request");
    }
    Ok(id)
}

fn post_key(path: &str) -> Result<&str> {
    let inner = path.strip_prefix(ARTICLE).ok_or("invalid_request")?;
    photo_key(
        inner
            .strip_suffix("/photo/")
            .or_else(|| inner.strip_suffix('/'))
            .unwrap_or(inner),
    )
}

fn gallery_url(prefix: &str, id: &str) -> Result<String> {
    let key = photo_key(id.strip_prefix(prefix).ok_or("invalid_request")?)?;
    Ok(format!("{BASE}{ARTICLE}{key}/photo/"))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "latest", "listing.archive")?]}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let pg = pg(v)?;
    let query = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    let mut url = port_support::absolute(
        BASE,
        if query.is_empty() {
            ARCHIVE
        } else {
            "/search/"
        },
    )?;
    if !query.is_empty() {
        url.query_pairs_mut().append_pair("keyword", query);
    }
    url.query_pairs_mut().append_pair("page", &pg.to_string());
    let body = match http(url.as_str()) {
        // The publisher's keyword endpoint uses HTTP 404 for no results.
        Err("not_found") if !query.is_empty() => return Ok(list_out(Vec::new(), None)),
        result => result?,
    };
    let doc = Node::parse(&body)?;
    let (cards, headline) = if query.is_empty() {
        (
            "a.item-news-b__container[href^='/gravure/news/'][href$='/photo/']",
            ".item-news-b__label",
        )
    } else {
        (
            "a.item-news-a__container[href^='/gravure/news/']",
            ".item-news-a__label",
        )
    };
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(cards)? {
        let href = card.attr("href")?;
        let Ok(key) = post_key(&href) else { continue };
        let Some(title) = card
            .one(headline)
            .and_then(|x| x.text().ok())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(cover) = card
            .one("img[src]")
            .and_then(|x| x.attr("src").ok())
            .and_then(|x| picture(&x).ok())
        else {
            continue;
        };
        if !seen.insert(key.to_string()) {
            continue;
        }
        let mut row = item(&format!("wpb:{key}"), &title, cover.as_str());
        row["url"] = json!(format!("{BASE}{ARTICLE}{key}/photo/"));
        row["status"] = json!("completed");
        rows.push(row);
    }
    let next = doc.all("a.navi-pager-a__button[href]")?.iter().any(|node| {
        let Ok(raw) = node.attr("href") else {
            return false;
        };
        let Ok(link) = port_support::absolute(BASE, &raw) else {
            return false;
        };
        link.path() == url.path()
            && link
                .query_pairs()
                .any(|(k, v)| k == "page" && v.parse::<usize>() == Ok(pg + 1))
    });
    Ok(list_out(rows, next.then_some(pg + 1)))
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}']"))
        .and_then(|x| x.attr("content").ok())
}

fn gallery(url: &str) -> Result<(Node, Vec<Url>)> {
    let doc = Node::parse(&http(url)?)?;
    let mut urls = Vec::new();
    let mut seen = BTreeSet::new();
    // Desktop/mobile galleries may repeat their complete slide lists.
    // Keep first occurrence and exclude suggestions outside the carousel.
    for cover in doc.all(".carousel-gallery-a__list__item .item-news-c__pict img[src]")? {
        let url = picture(&cover.attr("src")?)?;
        if seen.insert(url.to_string()) {
            urls.push(url);
        }
    }
    if urls.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok((doc, urls))
}

fn headline(doc: &Node) -> Result<String> {
    let title = doc.require("h1.bar-entry-a__label")?.text()?;
    Ok(title
        .strip_prefix("【画像・写真】")
        .unwrap_or(&title)
        .trim()
        .to_string())
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let url = gallery_url("wpb:", id)?;
    let (doc, images) = gallery(&url)?;
    let image = meta(&doc, "image")
        .and_then(|x| picture(&x).ok())
        .unwrap_or_else(|| images[0].clone());
    let mut row = item(id, &headline(&doc)?, image.as_str());
    row["url"] = json!(url);
    row["status"] = json!("completed");
    row["tags"] = json!(["グラビア"]);
    if let Some(desc) = meta(&doc, "description") {
        row["description"] = json!(desc);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let url = gallery_url("wpb:", id)?;
    let (doc, images) = gallery(&url)?;
    let key = id.strip_prefix("wpb:").ok_or("invalid_request")?;
    Ok(alloc::vec![C {
        id: format!("wpb-gallery:{key}"),
        title: headline(&doc)?,
        url,
        order: 0,
        count: Some(images.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let url = gallery_url("wpb-gallery:", id)?;
    let (_, images) = gallery(&url)?;
    Ok(images
        .into_iter()
        .enumerate()
        .map(|(n, src)| page_value(id, &n.to_string(), n, src.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
