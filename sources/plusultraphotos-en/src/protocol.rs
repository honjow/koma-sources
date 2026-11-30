const ARCHIVE: &str = "https://plusultraentertainment.com/photos/";
const WORK: &str = "plusultra:event:";
const CHAPTER: &str = "plusultra:album:";
const ROOT_2025: &str = "awesome-con-2025-photos";
const LINK: &str = "a.eg-view-gallery-skin-element-1[href]";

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
    host == "plusultraentertainment.com"
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    (u.path().starts_with("/wp-content/uploads/")
        && u.query().is_none()
        && u.fragment().is_none()
        && is_picture(&u))
    .then_some(u)
}

fn slug(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 120
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(s)
}

fn event_prefix(s: &str) -> bool {
    [
        "animenyc-",
        "anime-frontier-",
        "awesome-con-",
        "otakon-",
        "plus-ultra-katsucon-",
        "plus-ultra-animenyc-",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}

fn work_slug(s: &str) -> Option<&str> {
    slug(s).filter(|p| {
        event_prefix(p)
            && [
                "photos",
                "photobooth",
                "photography",
                "after-party",
                "afterparty",
                "kickoff",
            ]
            .iter()
            .any(|k| p.contains(k))
    })
}

fn nested_slug(s: &str) -> Option<&str> {
    slug(s).filter(|p| {
        p.starts_with("awesome-con-") && (p.contains("photobooth") || p.contains("cosplay-meetup"))
    })
}

fn site_slug(raw: &str) -> Option<String> {
    let u = image_url(raw).ok()?;
    if u.query().is_some() || u.fragment().is_some() {
        return None;
    }
    slug(u.path().trim_matches('/')).map(String::from)
}

fn path(s: &str) -> String {
    format!("{BASE}/{s}/")
}

struct Album {
    slug: String,
    title: String,
    cover: String,
}

impl Album {
    fn row(&self) -> Value {
        let mut row = item(&format!("{WORK}{}", self.slug), &self.title, &self.cover);
        row["url"] = json!(path(&self.slug));
        row["authors"] = json!(["Plus Ultra Entertainment"]);
        row["status"] = json!("completed");
        row
    }
}

fn entries(doc: &Node, valid: fn(&str) -> Option<&str>) -> Result<Vec<Album>> {
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    for card in doc.all(".esg-grid li")? {
        let Some(link) = card.one(LINK) else {
            continue;
        };
        let Some(s) = site_slug(&link.attr("href")?).filter(|s| valid(s).is_some()) else {
            continue;
        };
        let title = text(&card, ".eg-view-gallery-skin-element-3");
        if title.is_empty() || !seen.insert(s.clone()) {
            continue;
        }
        let cover = picture(&attr(&card, "img.esg-entry-media-img", "src"))
            .map(|u| u.to_string())
            .unwrap_or_default();
        entries.push(Album {
            slug: s,
            title,
            cover,
        });
    }
    Ok(entries)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = entries(&Node::parse(&http(ARCHIVE)?)?, work_slug)?;
    if search {
        let q = search_term(v);
        rows.retain(|x| x.title.to_lowercase().contains(&q));
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows.into_iter().map(|x| x.row()).collect(), 6)
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(work_slug)
        .ok_or("invalid_request")
}

fn gallery(s: &str) -> Result<Node> {
    Node::parse(&http(&path(s))?)
}

fn site_title(doc: &Node) -> Result<String> {
    let x = text(doc, "title");
    let title = x
        .strip_suffix(" – Plus Ultra Entertainment")
        .unwrap_or(&x)
        .trim();
    if title.is_empty() {
        return Err("parse_error");
    }
    Ok(title.into())
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("article.esg-entry-skin-lowtempo-photo-skin .esg-entry-media img.esg-entry-media-img")?
        .into_iter()
        .filter_map(|im| {
            let u = picture(&im.attr("src").ok()?)?;
            seen.insert(u.to_string()).then_some(u)
        })
        .collect())
}

fn details(v: &Value) -> Result<Value> {
    let s = work(v)?;
    let doc = gallery(s)?;
    let cover = if s == ROOT_2025 {
        entries(&doc, nested_slug)?
            .into_iter()
            .map(|a| a.cover)
            .find(|c| !c.is_empty())
            .unwrap_or_default()
    } else {
        photos(&doc)?
            .first()
            .map(|u| u.to_string())
            .unwrap_or_default()
    };
    Ok(Album {
        slug: s.into(),
        title: site_title(&doc)?,
        cover,
    }
    .row())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let s = work(v)?;
    let doc = gallery(s)?;
    if s == ROOT_2025 {
        let albums = entries(&doc, nested_slug)?;
        return Ok(albums
            .into_iter()
            .enumerate()
            .map(|(order, a)| C {
                id: format!("{CHAPTER}{}", a.slug),
                title: a.title,
                url: path(&a.slug),
                order,
                count: None,
            })
            .collect());
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{s}"),
        title: site_title(&doc)?,
        url: path(s),
        order: 0,
        count: Some(photos(&doc)?.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let s = chapter
        .strip_prefix(CHAPTER)
        .filter(|s| *s != ROOT_2025 && (work_slug(s).is_some() || nested_slug(s).is_some()))
        .ok_or("invalid_request")?;
    let photos = photos(&gallery(s)?)?;
    if photos.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(photos
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
