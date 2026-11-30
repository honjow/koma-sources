const ARCHIVE: &str = "https://skv-net.ch/mobilegallery/allgallery.php";
const WORK: &str = "skv:gallery:";
const CHAPTER: &str = "skv:album:";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "order",
            "filter.order",
            &[("", "filter.newest"), ("oldest", "filter.oldest")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "skv-net.ch"
}

fn site_url(raw: &str) -> Option<Url> {
    let u = Url::parse(ARCHIVE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    u.fragment().is_none().then_some(u)
}

fn thumb(raw: &str) -> Option<Url> {
    let u = site_url(raw)?;
    (u.path().starts_with("/gallery/userImages/") && u.query().is_none() && is_picture(&u))
        .then_some(u)
}

fn photo(u: &Url) -> Option<&str> {
    let key = u.query()?.strip_prefix("p=")?;
    (u.path() == "/mobilegallery/getImage.php"
        && key.len() == 40
        && key.bytes().all(|b| b.is_ascii_hexdigit()))
    .then_some(key)
}

fn id(u: &Url) -> Option<u64> {
    (u.path() == "/mobilegallery/gallery.php").then_some(())?;
    positive(u.query()?.strip_prefix("a=")?)
}

fn cosplay(title: &str) -> bool {
    title.to_ascii_lowercase().contains("cosplay")
}

fn path(id: u64) -> String {
    format!("{BASE}/mobilegallery/gallery.php?a={id}")
}

fn row(id: u64, title: &str, cover: &str) -> Value {
    let mut out = item(&format!("{WORK}{id}"), title, cover);
    out["url"] = json!(path(id));
    out["authors"] = json!(["s-master"]);
    out["status"] = json!("completed");
    out
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let mut ids = BTreeSet::new();
    let mut rows = Vec::new();
    for a in doc.all("a[href^='gallery.php?a=']")? {
        let Some(k) = site_url(&a.attr("href")?).and_then(|u| id(&u)) else {
            continue;
        };
        let title = text(&a, "h2");
        if !cosplay(&title) || !title.to_lowercase().contains(&q) || !ids.insert(k) {
            continue;
        }
        let cover = thumb(&attr(&a, "img[src]", "src"))
            .map(|u| u.to_string())
            .unwrap_or_default();
        rows.push(row(k, &title, &cover));
    }
    if search && filter_value(v, "order", &["oldest"])? == "oldest" {
        rows.reverse();
    }
    browse_page(v, rows, 12)
}

fn work(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn album(id: u64) -> Result<(String, Node)> {
    let doc = Node::parse(&http(&path(id))?)?;
    let title = text(&doc, "title");
    if !cosplay(&title) {
        return Err("not_found");
    }
    Ok((title, doc))
}

fn details(v: &Value) -> Result<Value> {
    let k = work(v)?;
    let (title, doc) = album(k)?;
    let cover = thumb(&attr(
        &doc,
        "[data-role='content'] a[href^='getImage.php?p='] img",
        "src",
    ))
    .map(|u| u.to_string())
    .unwrap_or_default();
    Ok(row(k, &title, &cover))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("[data-role='content'] a[href^='getImage.php?p=']")?
        .into_iter()
        .filter_map(|a| {
            let u = site_url(&a.attr("href").ok()?)?;
            let key = photo(&u)?;
            seen.insert(key.to_string()).then_some(u)
        })
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let k = work(v)?;
    let (title, doc) = album(k)?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{k}"),
        title,
        url: path(k),
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let k = chapter
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    let (_, doc) = album(k)?;
    Ok(photos(&doc)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let u = thumb(raw)
        .or_else(|| site_url(raw).filter(|u| photo(u).is_some()))
        .ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
