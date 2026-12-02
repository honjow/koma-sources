const WORK: &str = "chinacos:work:";
const CHAPTER: &str = "chinacos:chapter:";
const ALBUM: &str = "%E4%B8%AD%E8%8F%AF%E3%82%B3%E3%82%B9%E3%83%97%E3%83%AC";
const GALLERY_ROOT: &str = "/photo/nggallery/";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r, "archive", "listing.archive")?,
        listing(r, "asia", "filter.asia")?,
        listing(r, "japan", "filter.japan")?
    ]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(vec![localized_filter(
        r,
        "edition",
        "filter.edition",
        &[
            ("", "filter.all"),
            ("asia", "filter.asia"),
            ("japan", "filter.japan"),
        ],
    )?]))
}

fn allowed_image_host(host: &str) -> bool {
    host == "china-cos.net"
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    (u.fragment().is_none() && is_picture(&u) && u.path().starts_with("/wp-content/gallery/"))
        .then_some(u)
}

fn official_url(raw: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, raw).ok()?;
    (u.origin().ascii_serialization() == BASE && u.fragment().is_none() && u.query().is_none())
        .then_some(u)
}

fn escaped_slug(raw: &str) -> Option<&str> {
    let mut b = raw.bytes();
    if raw.is_empty() || raw.len() > 650 || raw.eq(".") || raw.eq("..") {
        return None;
    }
    while let Some(c) = b.next() {
        if c == b'%' {
            let a = b.next()?;
            let b = b.next()?;
            if !a.is_ascii_hexdigit()
                || !b.is_ascii_hexdigit()
                || matches!(
                    (a, b),
                    (b'2', b'f' | b'F') | (b'5', b'c' | b'C') | (b'0', b'0')
                )
            {
                return None;
            }
        } else if !(c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.')) {
            return None;
        }
    }
    Some(raw)
}

fn route(u: &Url) -> Option<(&str, &str)> {
    let rest = u.path().strip_prefix(GALLERY_ROOT)?;
    let (album, rest) = rest.split_once('/')?;
    if !album.eq_ignore_ascii_case(ALBUM) {
        return None;
    }
    let rest = rest.trim_end_matches('/');
    let (slug, sub) = rest.split_once('/').unwrap_or((rest, ""));
    Some((escaped_slug(slug)?, sub))
}

fn image_slug(u: &Url) -> Option<&str> {
    let (_, route) = route(u)?;
    let image = if let Some(native_page) = route.strip_prefix("page/") {
        let (page, image) = native_page.split_once('/')?;
        positive(page)?;
        image
    } else {
        route
    };
    escaped_slug(image.strip_prefix("image/")?)
}

fn gallery_url(slug: &str, page: usize) -> String {
    let url = format!("{BASE}{GALLERY_ROOT}{ALBUM}/{slug}");
    if page == 1 {
        url
    } else {
        format!("{url}/page/{page}")
    }
}

struct Card {
    round: u64,
    title: String,
    date: String,
    slug: String,
    cover: Option<Url>,
}

impl Card {
    fn value(&self) -> Value {
        let mut row = item(
            &format!("{WORK}{}", self.round),
            &self.title,
            self.cover.as_ref().map_or("", Url::as_str),
        );
        row["url"] = json!(gallery_url(&self.slug, 1));
        row["authors"] = json!(["中華コスプレ大会実行委員会"]);
        row["status"] = json!("completed");
        if !self.date.is_empty() {
            row["description"] = json!(self.date);
        }
        row
    }
}

fn cards() -> Result<Vec<Card>> {
    let doc = Node::parse(&http(&format!("{BASE}/photo"))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".ngg-albumcontent")?
        .into_iter()
        .filter_map(|node| {
            let title = text(&node, ".ngg-albumtitle a");
            let round = positive(title.strip_prefix('第')?.split_once('回')?.0)?;
            let href = official_url(&attr(&node, ".ngg-albumtitle a", "href"))?;
            let (slug, sub) = route(&href)?;
            if !sub.is_empty() || !seen.insert(round) {
                return None;
            }
            let cover = picture(&attr(&node, ".ngg-thumbnail img", "src"));
            Some(Card {
                round,
                title,
                date: text(&node, ".ngg-description p"),
                slug: slug.to_string(),
                cover,
            })
        })
        .collect())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let edition = if search {
        filter_value(v, "edition", &["asia", "japan"])?
    } else {
        match v["args"]["listingId"].as_str() {
            None | Some("archive") => "",
            Some(edition @ ("asia" | "japan")) => edition,
            _ => return Err("invalid_request"),
        }
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let rows = cards()?
        .into_iter()
        .filter(|c| {
            (edition.is_empty()
                || c.title.contains(if edition == "asia" {
                    "アジア大会"
                } else {
                    "日本大会"
                }))
                && (c.title.to_lowercase().contains(&q) || c.date.contains(&q))
        })
        .map(|c| c.value())
        .collect();
    browse_page(v, rows, 8)
}

fn work(v: &Value) -> Result<Card> {
    let id = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")?;
    cards()?
        .into_iter()
        .find(|x| x.round == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    Ok(work(v)?.value())
}

fn gallery(slug: &str, page: usize) -> Result<Node> {
    let doc = Node::parse(&http(&gallery_url(slug, page))?)?;
    if doc.one(".ngg-galleryoverview[data-gallery-id]").is_none() {
        return Err("chapter_unavailable");
    }
    if page > 1 && text(&doc, ".ngg-navigation .current") != page.to_string() {
        return Err("chapter_unavailable");
    }
    Ok(doc)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let card = work(v)?;
    let doc = gallery(&card.slug, 1)?;
    let last = doc
        .all(".ngg-navigation a[data-pageid]")?
        .into_iter()
        .filter_map(|node| node.attr("data-pageid").ok()?.parse::<usize>().ok())
        .filter(|n| *n <= 500)
        .max()
        .unwrap_or(1);
    let first_count = page_rows(&doc)?.len();
    Ok((1..=last)
        .map(|page| C {
            id: format!("{CHAPTER}{}:{page}", card.slug),
            title: if last == 1 {
                card.title.clone()
            } else {
                format!("{} · {page}/{last}", card.title)
            },
            url: gallery_url(&card.slug, page),
            order: page - 1,
            count: (page == 1).then_some(first_count),
        })
        .collect())
}

fn thumbnail_original(node: &Node) -> Option<Url> {
    let filename = node.attr("data-image-name").ok()?;
    if filename.is_empty()
        || filename == "."
        || filename == ".."
        || filename.contains(['/', '\\'])
        || filename.chars().any(char::is_control)
    {
        return None;
    }
    let mut original = picture(&attr(node, "img.ngg-gallery-thumbnail-img", "src"))?;
    let cached = original
        .path()
        .rsplit_once("/cache/")?
        .1
        .split_once("-nggid")?
        .0
        .to_string();
    original
        .path_segments_mut()
        .ok()?
        .pop()
        .pop()
        .push(&filename);
    original.set_query(None);
    if !original
        .path()
        .rsplit('/')
        .next()?
        .eq_ignore_ascii_case(&cached)
    {
        return None;
    }
    picture(original.as_str())
}

fn page_rows(doc: &Node) -> Result<Vec<(u64, Url)>> {
    // The featured photo repeats the first thumbnail. NextGEN's cache URL
    // embeds the original filename. Unicode single-photo routes have been
    // observed to return the first photo instead of the selected one.
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".ngg-galleryoverview a[data-image-id][href]")?
        .into_iter()
        .filter_map(|node| {
            let key = positive(&node.attr("data-image-id").ok()?)?;
            let href = node.attr("href").ok()?;
            let u = picture(&href)
                .or_else(|| thumbnail_original(&node))
                .or_else(|| {
                    let u = official_url(&href)?;
                    image_slug(&u)?;
                    Some(u)
                })?;
            seen.insert(key).then_some((key, u))
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let chapter_id = chapter.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let (slug, page) = chapter_id.rsplit_once(':').ok_or("invalid_request")?;
    let slug = escaped_slug(slug).ok_or("invalid_request")?;
    let page = page
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n <= 500)
        .ok_or("invalid_request")?;
    Ok(page_rows(&gallery(slug, page)?)?
        .into_iter()
        .enumerate()
        .map(|(i, (key, u))| page_value(chapter, &key.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let href = args_id(v, "url")?;
    let url = if let Some(u) = picture(href) {
        u
    } else {
        let u = official_url(href).ok_or("invalid_request")?;
        let slug = image_slug(&u).ok_or("invalid_request")?;
        let doc = Node::parse(&http(u.as_str())?)?;
        let current = doc.require(".ngg-basic-thumbnails-carousel > a[data-src]")?;
        if !current.attr("data-image-slug")?.eq_ignore_ascii_case(slug) {
            return Err("chapter_unavailable");
        }
        picture(&current.attr("href")?).ok_or("chapter_unavailable")?
    };
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
