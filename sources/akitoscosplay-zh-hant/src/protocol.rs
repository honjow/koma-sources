const ARCHIVE: &str = "https://akitosbus.pixnet.net/albums";
const ARCHIVE_PAGE_LIMIT: usize = 30;
const EVENTS: &[(&str, &str)] = &[
    ("", "filter.any"),
    ("ff", "filter.ff"),
    ("pf", "filter.pf"),
    ("cwt", "filter.cwt"),
];

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "pimg.1px.tw" | "pic.pimg.tw")
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(s)?;
    let path = u.path();
    if (path.starts_with("/blog/akitosbus/album/") || path.starts_with("/akitosbus/"))
        && is_picture(&u)
        && u.fragment().is_none()
    {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn album_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && !s.starts_with('0') && s.bytes().all(|c| c.is_ascii_digit())
}

fn album_url(id: &str) -> Result<String> {
    if album_id(id) {
        Ok(format!("{ARCHIVE}/{id}"))
    } else {
        Err("invalid_request")
    }
}

fn url_for_page(url: &str, page: usize) -> String {
    if page == 1 {
        url.into()
    } else {
        format!("{url}?page={page}")
    }
}

fn has_next(node: &Node, url: &str, page: usize, selector: &str) -> Result<bool> {
    let next = url_for_page(url, page + 1);
    Ok(node
        .all(selector)?
        .iter()
        .any(|a| a.attr("href").is_ok_and(|u| u == next)))
}

fn is_cosplay(title: &str) -> bool {
    let t = title.to_lowercase();
    (t.contains("cosplay") || t.contains("場外cos") || t.contains("外拍cos"))
        && !["18+", "r18", "成人限定", "限制級"]
            .iter()
            .any(|s| t.contains(s))
}

fn public_album(raw: &str, id: Option<&str>) -> Result<()> {
    // The warning modal exists in all HTML. Its upstream configuration supplies the actual state.
    let data = raw
        .split_once("window.PIXNET = ")
        .map(|(_, s)| s)
        .ok_or("parse_error")?;
    let params: Value = serde_json::Deserializer::from_str(data)
        .into_iter::<Value>()
        .next()
        .ok_or("parse_error")?
        .map_err(|_| "parse_error")?;
    if params["name"] != "akitosbus" || params["album_id"].as_str() != id {
        return Err("not_found");
    }
    if params["options"]["AdultWarning"].as_bool() != Some(false) {
        return Err("chapter_locked");
    }
    Ok(())
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({
        "listings": [
            listing(r, "archive", "listing.archive")?,
            listing(r, "ff", "filter.ff")?,
            listing(r, "pf", "filter.pf")?,
            listing(r, "cwt", "filter.cwt")?
        ]
    }))
}

fn filters(r: &[u8]) -> Result<Value> {
    let labels = EVENTS
        .iter()
        .map(|(id, key)| label(r, key).map(|l| (*id, l)))
        .collect::<Result<Vec<_>>>()?;
    let options: Vec<_> = labels
        .iter()
        .map(|(id, name)| (*id, name.as_str()))
        .collect();
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "event",
            &label(r, "filter.event")?,
            "search",
            &options,
        )],
    ))
}

fn display(id: &str, title: &str, cover: &str, description: &str) -> Result<Value> {
    let image = picture(cover).ok();
    let mut m = item(id, title, image.as_ref().map_or("", Url::as_str));
    m["url"] = json!(album_url(id)?);
    m["authors"] = json!(["Akito.S"]);
    m["tags"] = json!(["Cosplay", "漫展攝影"]);
    m["status"] = json!("completed");
    m["description"] = json!(description);
    Ok(m)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let start = pg(v)?;
    let args = &v["args"];
    let q = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    let event = if search {
        port_support::filter(args, "event", EVENTS)?
    } else {
        match args["listingId"].as_str() {
            None | Some("" | "archive") => "",
            Some("ff") => "ff",
            Some("pf") => "pf",
            Some("cwt") => "cwt",
            Some(_) => return Err("invalid_request"),
        }
    };
    for page in start..=ARCHIVE_PAGE_LIMIT {
        let raw = http(&url_for_page(ARCHIVE, page))?;
        public_album(&raw, None)?;
        let dom = Node::parse(&raw)?;
        let next = (page < ARCHIVE_PAGE_LIMIT && has_next(&dom, ARCHIVE, page, "a[href]")?)
            .then_some(page + 1);
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for card in dom.all("a[href^='https://akitosbus.pixnet.net/albums/']")? {
            let href = card.attr("href")?;
            let id = href.trim_start_matches(ARCHIVE).trim_start_matches('/');
            let title = text(&card, "[data-slot='card-title']");
            let norm = title.to_lowercase();
            if !album_id(id)
                || !is_cosplay(&title)
                || !norm.contains(&q)
                || !norm.contains(event)
                || !seen.insert(id.to_string())
            {
                continue;
            }
            let cover = card
                .one("[data-slot='card-content'] img")
                .and_then(|n| n.attr("src").ok())
                .unwrap_or_default();
            items.push(display(
                id,
                &title,
                &cover,
                &text(&card, "[data-slot='card-description']"),
            )?);
        }
        if !items.is_empty() || next.is_none() {
            return Ok(list_out(items, next));
        }
    }
    Ok(list_out(Vec::new(), None))
}

fn og(node: &Node, key: &str) -> String {
    node.one(&format!("meta[property='og:{key}']"))
        .and_then(|n| n.attr("content").ok())
        .unwrap_or_default()
}

struct GalleryPage {
    title: String,
    description: String,
    photos: Vec<Url>,
    has_next: bool,
}

fn load_gallery(id: &str, page: usize) -> Result<GalleryPage> {
    let url = album_url(id)?;
    let raw = http(&url_for_page(&url, page))?;
    public_album(&raw, Some(id))?;
    let dom = Node::parse(&raw)?;
    let title = og(&dom, "title");
    let title = title.split(" | ").next().unwrap_or("").trim();
    if !is_cosplay(title) {
        return Err("not_found");
    }
    let mut photos = Vec::new();
    let mut seen = BTreeSet::new();
    for a in dom.require(".gallery")?.all("a.gallery-item[href]")? {
        let img = picture(&a.attr("href")?)?;
        if seen.insert(img.clone()) {
            photos.push(img);
        }
    }
    if photos.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(GalleryPage {
        title: title.into(),
        description: og(&dom, "description"),
        photos,
        has_next: has_next(&dom, &url, page, "a[data-slot='pagination-link']")?,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let item = load_gallery(id, 1)?;
    display(id, &item.title, item.photos[0].as_str(), &item.description)
}

fn chapters(r: &[u8], v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let id = args_id(v, "mangaId")?;
    let page = pg(v)?;
    let item = load_gallery(id, page)?;
    Ok((
        alloc::vec![C {
            id: format!("album:{id}:{page}"),
            title: label(r, "chapter.album_page")?.replace("{page}", &page.to_string()),
            url: url_for_page(&album_url(id)?, page),
            order: page - 1,
            count: Some(item.photos.len()),
        }],
        item.has_next.then_some(page + 1),
    ))
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (id, page) = chapter
        .strip_prefix("album:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let page = page
        .parse::<usize>()
        .ok()
        .filter(|p| *p > 0 && *p < 20000)
        .ok_or("invalid_request")?;
    let item = load_gallery(id, page)?;
    Ok(item
        .photos
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
