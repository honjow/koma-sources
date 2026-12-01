const ARCHIVE: &str = "https://www.ichigokitty.com/gallery.html";
const MEDIA: &str = "/uploads/1/1/6/5/116589657/";
const PAGE_SIZE: usize = 12;

struct Album {
    id: String,
    title: String,
    images: Vec<Url>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.ichigokitty.com"
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(BASE, raw)?.as_str())?;
    if !url.path().starts_with(MEDIA) || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn album_url(id: &str) -> String {
    format!("{ARCHIVE}#{id}-gallery")
}

fn catalog() -> Result<Vec<Album>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let mut title = String::new();
    let mut albums = Vec::new();
    let mut keys = BTreeSet::new();
    for block in
        dom.all(".wsite-section-elements > h2.wsite-content-title, .wsite-section-elements > div")?
    {
        let classes = block.attr("class").unwrap_or_default();
        if classes
            .split_whitespace()
            .any(|c| c == "wsite-content-title")
        {
            title = block.text()?;
            continue;
        }
        for gallery in block.all(".imageGallery")? {
            let id = gallery.attr("id")?;
            let id = id
                .strip_suffix("-gallery")
                .filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
                .ok_or("parse_error")?;
            if title.is_empty() || !keys.insert(id.to_string()) {
                continue;
            }
            let mut urls = BTreeSet::new();
            let mut images = Vec::new();
            for a in gallery.all("a[rel^='lightbox'][href]")? {
                let url = picture(&a.attr("href")?)?;
                if urls.insert(url.clone()) {
                    images.push(url);
                }
            }
            if !images.is_empty() {
                albums.push(Album {
                    id: id.into(),
                    title: title.clone(),
                    images,
                });
            }
        }
    }
    if albums.is_empty() {
        Err("parse_error")
    } else {
        Ok(albums)
    }
}

fn project(a: &Album) -> Value {
    let mut out = item(&a.id, &a.title, a.images[0].as_str());
    out["url"] = json!(album_url(&a.id));
    out["authors"] = json!(["Ichigokitty"]);
    out["status"] = json!("completed");
    out
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let original = label(r, "filter.original")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "order",
            &label(r, "filter.order")?,
            "search",
            &[("", &original), ("reverse", &reverse)]
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let page = pg(v)?;
    let mut albums = catalog()?;
    if search {
        let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        albums.retain(|a| a.title.to_lowercase().contains(&q));
        if port_support::filter(args, "order", &[("", ""), ("reverse", "")])? == "reverse" {
            albums.reverse();
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    Ok(list_out(
        albums
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(project)
            .collect(),
        (albums.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn album(id: &str) -> Result<Album> {
    if id.is_empty() || id.len() > 30 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_request");
    }
    catalog()?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let a = album(args_id(v, "mangaId")?)?;
    Ok(project(&a))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let a = album(id)?;
    Ok(alloc::vec![C {
        id: format!("gallery:{id}"),
        title: a.title,
        url: album_url(id),
        order: 0,
        count: Some(a.images.len())
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("gallery:").ok_or("invalid_request")?;
    let a = album(id)?;
    Ok(a.images
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
