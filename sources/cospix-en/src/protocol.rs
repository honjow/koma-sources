const WORK: &str = "cospix:work:";
const CHAPTER: &str = "cospix:album:";
const ARCHIVE: &str = "https://cospix.net/gallery";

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
    host == "cospix.net"
}

fn site_url(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.query().is_none() && u.fragment().is_none()).then_some(u)
}

fn hex_key(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn picture(raw: &str) -> Option<Url> {
    let u = site_url(raw)?;
    let mut segments = u.path().strip_prefix("/files/")?.split('/');
    let a = segments.next()?;
    let b = segments.next()?;
    let file = segments.next()?;
    let key = file.split('.').next()?;
    (segments.next().is_none()
        && hex_key(key)
        && a == &key[..3]
        && b == &key[3..6]
        && (file == key || is_picture(&u)))
    .then_some(u)
}

fn key(raw: &str) -> Option<(&str, &str)> {
    let (owner, id) = raw.split_once('/')?;
    if owner.is_empty()
        || owner.len() > 100
        || !owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        || owner == "."
        || owner == ".."
    {
        return None;
    }
    positive(id)?;
    Some((owner, id))
}

fn album_key(u: &Url) -> Option<String> {
    let (owner, id) = u.path().strip_prefix('/')?.split_once("/gallery/")?;
    let k = format!("{owner}/{id}");
    key(&k)?;
    Some(k)
}

fn album_path(id: &str) -> Result<String> {
    let (owner, num) = key(id).ok_or("invalid_request")?;
    Ok(format!("{BASE}/{owner}/gallery/{num}"))
}

struct Album {
    id: String,
    title: String,
    owner: String,
    cover: Url,
}

impl Album {
    fn row(&self) -> Result<Value> {
        let mut row = item(
            &format!("{WORK}{}", self.id),
            &self.title,
            self.cover.as_str(),
        );
        row["url"] = json!(album_path(&self.id)?);
        row["authors"] = json!([self.owner]);
        row["status"] = json!("completed");
        Ok(row)
    }
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let reverse = search && filter_value(v, "order", &["oldest"])? == "oldest";
    let doc = Node::parse(&http(ARCHIVE)?)?;
    for a in doc.all("a[href]")? {
        let Some(u) = site_url(&a.attr("href")?) else {
            continue;
        };
        let Some(id) = album_key(&u) else { continue };
        let names = a.all(".cpn-discover-text span")?;
        let [author, title] = names.as_slice() else {
            continue;
        };
        let owner = author.text()?;
        let title = title.text()?;
        let title = title.strip_suffix(" gallery").unwrap_or(&title);
        let Some(cover) = picture(&attr(&a, "img[src]", "src")) else {
            continue;
        };
        if (title.to_lowercase().contains(&q) || owner.to_lowercase().contains(&q))
            && seen.insert(id.clone())
        {
            rows.push(
                Album {
                    id,
                    title: title.into(),
                    owner,
                    cover,
                }
                .row()?,
            );
        }
    }
    if reverse {
        rows.reverse();
    }
    browse_page(v, rows, 5)
}

fn work(v: &Value) -> Result<&str> {
    let raw = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .ok_or("invalid_request")?;
    key(raw).ok_or("invalid_request")?;
    Ok(raw)
}

fn gallery(id: &str) -> Result<Node> {
    let doc = Node::parse(&http(&album_path(id)?)?)?;
    if doc.one(".cpn-gallery-image").is_none() {
        return Err("not_found");
    }
    Ok(doc)
}

fn metadata(doc: &Node, id: &str) -> Result<Album> {
    let title = attr(doc, "meta[property='og:title']", "content");
    let title = title.strip_suffix(" - Cospix").ok_or("parse_error")?;
    let (name, owner) = title.rsplit_once(" - ").ok_or("parse_error")?;
    let cover = picture(&attr(doc, ".cpn-gallery-image", "src")).ok_or("parse_error")?;
    Ok(Album {
        id: id.into(),
        title: name.into(),
        owner: owner.into(),
        cover,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = work(v)?;
    metadata(&gallery(id)?, id)?.row()
}

fn photos(doc: &Node, id: &str) -> Result<Vec<(String, String)>> {
    let prefix = album_path(id)? + "/";
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("a[id^='cpn_photo-'][href]")?
        .into_iter()
        .filter_map(|a| {
            let u = site_url(&a.attr("href").ok()?)?;
            let hash = u.as_str().strip_prefix(&prefix)?;
            if !hex_key(hash) || !seen.insert(hash.to_string()) {
                return None;
            }
            Some((hash.to_string(), u.to_string()))
        })
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work(v)?;
    let doc = gallery(id)?;
    let count = photos(&doc, id)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{id}"),
        title: metadata(&doc, id)?.title,
        url: album_path(id)?,
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    Ok(photos(&gallery(id)?, id)?
        .into_iter()
        .enumerate()
        .map(|(i, (hash, url))| page_value(chapter, &hash, i, &url))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let u = if let Some(u) = picture(raw) {
        u
    } else {
        let u = site_url(raw).ok_or("invalid_request")?;
        let (album, hash) = u.path().rsplit_once('/').ok_or("invalid_request")?;
        let album_url = Url::parse(&format!("{BASE}{album}")).map_err(|_| "invalid_request")?;
        album_key(&album_url)
            .filter(|_| hex_key(hash))
            .ok_or("invalid_request")?;
        let doc = Node::parse(&http(u.as_str())?)?;
        picture(&attr(&doc, "img[itemprop='image']", "src")).ok_or("chapter_unavailable")?
    };
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
