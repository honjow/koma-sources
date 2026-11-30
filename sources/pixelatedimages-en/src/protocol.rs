const INDEX: &str = "/gallery/dragon-con";
const IMAGE_HOST: &str = "pixelatedimages.s3.us-east-005.dream.io";
const PAGE_SIZE: usize = 8;

// This upstream album advertises 162 pictures. Its final HTML page serves
// HTTP 500, and the official lightbox marks image 16633 with a null URL.
const INCOMPLETE_ALBUM: &str = "dragon-con-2026/dragon-con-2026-thursday";

fn allowed_image_host(host: &str) -> bool {
    host == IMAGE_HOST
}

fn asset(raw: &str) -> Result<Url> {
    let u = image_url(raw)?;
    if !u.path().starts_with("/pictures/galleries/")
        || u.query().is_some()
        || u.fragment().is_some()
        || !is_picture(&u)
    {
        return Err("invalid_request");
    }
    Ok(u)
}

fn valid_year(s: &str) -> bool {
    s.strip_prefix("dragon-con-")
        .is_some_and(|year| year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
}

fn folder(s: &str) -> Result<&str> {
    let valid = match s.split_once('/') {
        None => valid_year(s),
        Some((year, day)) => {
            valid_year(year)
                && day.starts_with(year)
                && day.len() <= 80
                && day.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }
    };
    valid.then_some(s).ok_or("invalid_request")
}

fn page_url(id: &str) -> Result<String> {
    Ok(format!("{BASE}{INDEX}/{}/", folder(id)?))
}

struct Card {
    id: String,
    name: String,
    cover: String,
    summary: String,
    size: Option<usize>,
}

fn cards(root: &Node) -> Result<Vec<Card>> {
    let mut cards = Vec::new();
    let mut seen = BTreeSet::new();
    for el in root.all("main .pxGalleryContainer")? {
        let Some(a) = el.one("a.gallery-link[href]") else {
            continue;
        };
        let href = a.attr("href")?;
        let Some(id) = href
            .strip_prefix("/gallery/dragon-con/")
            .map(|s| s.trim_end_matches('/'))
        else {
            continue;
        };
        let name = text(&el, ".pxGalleryTitle").trim().to_string();
        if folder(id).is_err()
            || id == INCOMPLETE_ALBUM
            || name.is_empty()
            || !seen.insert(id.to_string())
        {
            continue;
        }
        let Some(cover) = a
            .one("img[src]")
            .and_then(|i| i.attr("src").ok())
            .and_then(|s| asset(&s).ok())
        else {
            continue;
        };
        let size = text(&el, ".size.summary")
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok());
        let summary = text(&el, ".pxGalleryDescription").trim().to_string();
        cards.push(Card {
            id: id.into(),
            name,
            cover: cover.to_string(),
            summary,
            size,
        });
    }
    Ok(cards)
}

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
            &[("", "filter.site"), ("reverse", "filter.reverse")],
        )?],
    ))
}

fn projection(c: &Card) -> Value {
    let mut row = item(&c.id, &c.name, &c.cover);
    row["authors"] = json!(["PixelatedImages"]);
    row["tags"] = json!(["Dragon Con", "Photography"]);
    row["description"] = json!(c.summary);
    row["url"] = json!(format!("{BASE}{INDEX}/{}/", c.id));
    row["status"] = json!("completed");
    row
}

fn roots() -> Result<Vec<Card>> {
    let root = Node::parse(&http(&format!("{BASE}{INDEX}"))?)?;
    let cards = cards(&root)?;
    if cards.is_empty() {
        return Err("parse_error");
    }
    Ok(cards)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search && !matches!(v["args"]["listingId"].as_str(), None | Some("archive")) {
        return Err("invalid_request");
    }
    let reverse = search && filter_value(v, "order", &["reverse"])? == "reverse";
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let mut rows = roots()?
        .iter()
        .filter(|c| c.name.to_lowercase().contains(&q))
        .map(projection)
        .collect::<Vec<_>>();
    if reverse {
        rows.reverse();
    }
    browse_page(v, rows, PAGE_SIZE)
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let entry = roots()?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or("not_found")?;
    Ok(projection(&entry))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    if !valid_year(id) {
        return Err("invalid_request");
    }
    let url = page_url(id)?;
    let root = Node::parse(&http(&url)?)?;
    let albums = cards(&root)?;
    if !albums.is_empty() {
        return Ok(albums
            .into_iter()
            .enumerate()
            .map(|(i, c)| C {
                url: format!("{BASE}{INDEX}/{}/", c.id),
                id: c.id,
                title: c.name,
                order: i,
                count: c.size,
            })
            .collect());
    }
    let count = root
        .one("input#pxiItemCount")
        .and_then(|n| n.attr("value").ok())
        .and_then(|s| s.parse().ok());
    if root.one("main a.image-link").is_none() {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: id.into(),
        title: text(&root, "main h1"),
        url,
        order: 0,
        count,
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    if id == INCOMPLETE_ALBUM {
        return Err("chapter_unavailable");
    }
    let first = page_url(id)?;
    let chapter = Url::parse(&first).map_err(|_| "invalid_request")?;
    let mut url = chapter.clone();
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for n in 1..=80 {
        let root = Node::parse(&http(url.as_str())?)?;
        let expected = root
            .one("input#pxiItemCount")
            .and_then(|x| x.attr("value").ok())
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or("chapter_unavailable")?;
        if expected == 0 {
            return Err("chapter_unavailable");
        }
        for node in root.all("main a.image-link[href][data-photo]")? {
            let key = node.attr("data-photo")?;
            let path = asset(&node.attr("href")?)?;
            if !seen.insert(key.clone()) {
                return Err("parse_error");
            }
            result.push(page_value(id, &key, result.len(), path.as_str()));
        }
        let Some(next) = root.one("main a[rel='next'][href]") else {
            return if result.len() == expected {
                Ok(result)
            } else {
                Err("parse_error")
            };
        };
        let link = chapter
            .join(&next.attr("href")?)
            .map_err(|_| "parse_error")?;
        if link.origin() != chapter.origin()
            || link.path().trim_end_matches('/') != chapter.path().trim_end_matches('/')
            || link.fragment().is_some()
            || !link
                .query_pairs()
                .any(|(k, v)| k == "page" && v.parse::<usize>() == Ok(n + 1))
        {
            return Err("parse_error");
        }
        url = link;
    }
    Err("result_too_large")
}

fn image_request(v: &Value) -> Result<Value> {
    let u = asset(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
