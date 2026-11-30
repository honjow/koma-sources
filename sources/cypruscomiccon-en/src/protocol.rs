const ARCHIVE: &str = "https://new.cypruscomiccon.org/gallery";
const WORK: &str = "cypruscc:gallery:";
const CHAPTER: &str = "cypruscc:album:";
const PER_PAGE: usize = 72;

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
    host == "cdn.cypruscomiccon.org"
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    if u.fragment().is_some() || u.query().is_some() || !is_picture(&u) {
        return None;
    }
    ["/uploads/galleries/", "/uploads/legacy-galleries/"]
        .iter()
        .any(|p| u.path().starts_with(p))
        .then_some(u)
}

fn slug(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 160
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'))
    .then_some(s)
}

fn art_title(title: &str) -> bool {
    let title = title.to_ascii_lowercase();
    ["cosplay", "photobooth", "masquerade"]
        .iter()
        .any(|s| title.contains(s))
}

fn url(s: &str) -> String {
    format!("{ARCHIVE}/{s}")
}

fn row(s: &str, title: &str, cover: &str) -> Value {
    let mut a = item(&format!("{WORK}{s}"), title, cover);
    a["url"] = json!(url(s));
    a["authors"] = json!(["Cyprus Comic Con"]);
    a["status"] = json!("completed");
    a
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for y in doc.all("main .ccc-gallery-year")? {
        let year = text(&y, "h2");
        let year = if year.is_empty() {
            text(&y, "summary strong")
        } else {
            year
        };
        for a in y.all("a.ccc-gallery-card[href]")? {
            let name = text(&a, "strong");
            if !art_title(&name) || text(&a, ".ccc-gallery-card__action").starts_with("Open 0 ") {
                continue;
            }
            if !format!("{year} {name}").to_lowercase().contains(&q) {
                continue;
            }
            let href = a.attr("href")?;
            let Some(s) = href.strip_prefix("/gallery/").and_then(slug) else {
                continue;
            };
            if !seen.insert(s.to_string()) {
                continue;
            }
            let cover = picture(&attr(&a, "img[src]", "src"))
                .map(|u| u.to_string())
                .unwrap_or_default();
            let title = if !year.is_empty() && !name.contains(&year) {
                format!("{year} · {name}")
            } else {
                name
            };
            let mut item = row(s, &title, &cover);
            if !year.is_empty() {
                item["tags"] = json!([year]);
            }
            rows.push(item);
        }
    }
    if search && filter_value(v, "order", &["oldest"])? == "oldest" {
        rows.reverse();
    }
    browse_page(v, rows, 6)
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(slug)
        .ok_or("invalid_request")
}

fn gallery(s: &str, n: usize) -> Result<(String, Value)> {
    let path = if n == 1 {
        url(s)
    } else {
        format!("{}?page={n}", url(s))
    };
    let html = http(&path)?;
    let (head, body) = html
        .split_once("<script type=\"application/ld+json\">")
        .ok_or("parse_error")?;
    let _ = head;
    let raw = body.split_once("</script>").ok_or("parse_error")?.0;
    let info: Value = serde_json::from_str(raw).map_err(|_| "parse_error")?;
    let title = info["name"].as_str().ok_or("parse_error")?;
    if info["@type"] != "ImageGallery" || !art_title(title) {
        return Err("not_found");
    }
    Ok((html, info))
}

fn count(info: &Value) -> Result<usize> {
    let n = info["numberOfItems"]
        .as_u64()
        .filter(|n| (1..=10000).contains(n))
        .ok_or("parse_error")?;
    Ok(n as usize)
}

fn details(v: &Value) -> Result<Value> {
    let s = work(v)?;
    let (_, info) = gallery(s, 1)?;
    let cover = info["associatedMedia"][0]["thumbnailUrl"]
        .as_str()
        .and_then(picture)
        .map(|u| u.to_string())
        .unwrap_or_default();
    let title = info["name"].as_str().ok_or("parse_error")?;
    let mut row = row(s, title, &cover);
    if let Some(d) = info["description"]
        .as_str()
        .filter(|t| !t.trim().is_empty())
    {
        row["description"] = json!(d);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let s = work(v)?;
    let (_, info) = gallery(s, 1)?;
    let count = count(&info)?;
    let name = info["name"].as_str().ok_or("parse_error")?;
    Ok((0..count.div_ceil(PER_PAGE))
        .map(|i| {
            let n = i + 1;
            C {
                id: format!("{CHAPTER}{s}:{n}"),
                title: format!("{name} · {n}"),
                url: format!("{}?page={n}", url(s)),
                order: i,
                count: Some((count - i * PER_PAGE).min(PER_PAGE)),
            }
        })
        .collect())
}

fn photos(html: &str) -> Result<Value> {
    // JSON-LD is capped at 12 images. The site's lightbox receives the whole
    // current page in Flight data. Parse only the JSON strings and photo array.
    let mut payload = String::new();
    for chunk in html.split("<script>self.__next_f.push(").skip(1) {
        let Some((raw, _)) = chunk.split_once(")</script>") else {
            continue;
        };
        let data: Value = serde_json::from_str(raw).map_err(|_| "parse_error")?;
        if data[0] == 1 {
            if let Some(s) = data[1].as_str() {
                payload.push_str(s);
            }
        }
    }
    let (_, after) = payload.split_once("\"photos\":[").ok_or("parse_error")?;
    let offset = payload.len() - after.len() - 1;
    serde_json::Deserializer::from_str(&payload[offset..])
        .into_iter::<Value>()
        .next()
        .ok_or("parse_error")?
        .map_err(|_| "parse_error")
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (s, n) = chapter
        .strip_prefix(CHAPTER)
        .and_then(|c| c.rsplit_once(':'))
        .ok_or("invalid_request")?;
    let s = slug(s).ok_or("invalid_request")?;
    let n = positive(n).filter(|n| *n <= 139).ok_or("invalid_request")? as usize;
    let (html, info) = gallery(s, n)?;
    let count = count(&info)?;
    if n > count.div_ceil(PER_PAGE) {
        return Err("not_found");
    }
    let data = photos(&html)?;
    let data = data.as_array().ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for p in data {
        let u = p["url"].as_str().and_then(picture).ok_or("parse_error")?;
        if !seen.insert(u.to_string()) {
            continue;
        }
        let i = rows.len();
        rows.push(page_value(chapter, &(i + 1).to_string(), i, u.as_str()));
    }
    if rows.len() != (count - (n - 1) * PER_PAGE).min(PER_PAGE) {
        return Err("parse_error");
    }
    Ok(rows)
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
