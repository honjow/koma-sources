const ARCHIVE: &str = "https://justadamscott.me/dragoncon/";
const HOST: &str = "justadamscott.me";
const MEDIA_HOST: &str = "i0.wp.com";
const MEDIA_PATH: &str = "/justadamscott.me/wp-content/uploads/";
const PAGE_SIZE: usize = 12;

struct Album {
    id: String,
    title: String,
    cover: Url,
}

struct Photo {
    id: String,
    url: Url,
}

fn allowed_image_host(host: &str) -> bool {
    host == MEDIA_HOST
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(raw)?;
    if !url.path().starts_with(MEDIA_PATH) || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn valid_id(id: &str) -> bool {
    id.starts_with("dragoncon-")
        && id.len() <= 100
        && id.len() > "dragoncon-".len()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn album_url(id: &str) -> String {
    format!("{BASE}/envira/{id}/")
}

fn album_id(href: &str) -> Result<String> {
    let url = port_support::absolute(BASE, href)?;
    let id = url
        .path()
        .strip_prefix("/envira/")
        .and_then(|path| path.strip_suffix('/'))
        .filter(|id| valid_id(id))
        .ok_or("invalid_request")?;
    if url.scheme() != "https"
        || url.host_str() != Some(HOST)
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(id.into())
}

fn directory() -> Result<Vec<Album>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for n in dom.all(".dc-album-item")? {
        let link = n.require("a.dc-album-link[href]")?;
        let id = album_id(&link.attr("href")?)?;
        if !seen.insert(id.clone()) {
            continue;
        }
        let title = n.require(".dc-album-title")?.text()?;
        let img = n.require("img.dc-album-img")?;
        let cover = img
            .attr("data-lazy-src")
            .and_then(|s| picture(&s))
            .or_else(|_| img.attr("src").and_then(|s| picture(&s)))?;
        if title.is_empty() {
            return Err("parse_error");
        }
        items.push(Album { id, title, cover });
    }
    if items.is_empty() {
        Err("parse_error")
    } else {
        Ok(items)
    }
}

fn display(album: &Album) -> Value {
    let mut m = item(&album.id, &album.title, album.cover.as_str());
    m["url"] = json!(album_url(&album.id));
    m["authors"] = json!(["Adam Scott"]);
    m["tags"] = json!(["DragonCon", "Cosplay", "35mm film photography"]);
    m["status"] = json!("completed");
    m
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
            &[("", &original), ("reverse", &reverse)],
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let start = (pg(v)? - 1) * PAGE_SIZE;
    let mut albums = directory()?;
    if search {
        let q = v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        albums.retain(|album| album.title.to_lowercase().contains(&q) || "adam scott".contains(&q));
        match v["args"]["filters"]["order"].as_str() {
            None | Some("" | "original") => {}
            Some("reverse") => albums.reverse(),
            _ => return Err("invalid_request"),
        }
    }
    let next = (albums.len() > start + PAGE_SIZE).then_some(start / PAGE_SIZE + 2);
    Ok(list_out(
        albums
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(display)
            .collect(),
        next,
    ))
}

fn read_album(id: &str) -> Result<(String, Vec<Photo>)> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let dom = Node::parse(&http(&album_url(id))?)?;
    let title = dom.require("meta[property='og:title']")?.attr("content")?;
    let title = title.strip_suffix(" - Behind The Lens").unwrap_or(&title);
    let mut urls = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut photos = Vec::new();
    for a in dom.all(".envira-gallery-wrap a.envira-gallery-link[href]")? {
        let full = picture(&a.attr("href")?)?;
        let image = a.require("img[data-envira-src]")?;
        // The photographer's responsive rendition is suitable for the reader.
        // The same site's lightbox originals can exceed 19 MiB per image.
        let url = picture(&image.attr("data-envira-src")?)?;
        let id = a.attr("data-envira-item-id")?;
        if full.path() != url.path()
            || id.is_empty()
            || !id.bytes().all(|b| b.is_ascii_digit())
            || !ids.insert(id.clone())
            || !urls.insert(url.path().to_string())
        {
            return Err("parse_error");
        }
        photos.push(Photo { id, url });
    }
    if title.is_empty() || photos.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok((title.into(), photos))
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (title, photos) = read_album(id)?;
    let album = Album {
        id: id.into(),
        title,
        cover: photos[0].url.clone(),
    };
    let mut m = display(&album);
    m["description"] = json!(format!(
        "Adam Scott’s public DragonCon 35mm film gallery. {} photographs.",
        photos.len()
    ));
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (title, photos) = read_album(id)?;
    Ok(alloc::vec![C {
        id: format!("gallery:{id}"),
        title,
        url: album_url(id),
        order: 0,
        count: Some(photos.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("gallery:").ok_or("invalid_request")?;
    let (_, photos) = read_album(id)?;
    Ok(photos
        .iter()
        .enumerate()
        .map(|(index, p)| page_value(chapter, &p.id, index, p.url.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
