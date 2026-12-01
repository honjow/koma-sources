const ARCHIVE: &str = "https://www.the-variant.com/previous-spotlights/";
const DOMAIN: &str = "www.the-variant.com";
const MEDIA: &str = "images-pw.pixieset.com";
const PAGE_SIZE: usize = 12;
const YEARS: &[&str] = &["2025", "2024", "2023", "2022", "2021", "2020", "2019"];

struct Spotlight {
    id: String,
    month: String,
    cover: Option<Url>,
}

fn allowed_image_host(host: &str) -> bool {
    host == MEDIA
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if u.path().starts_with("/site/2YEML6/") && u.fragment().is_none() && is_picture(&u) {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn spotlight_id(s: &str) -> Option<String> {
    let u = port_support::absolute(BASE, s).ok()?;
    let id = u.path().trim_matches('/');
    (u.scheme() == "https"
        && matches!(u.host_str(), Some(DOMAIN | "the-variant.com"))
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.query().is_none()
        && valid_slug(id))
    .then(|| id.into())
}

fn image(n: &Node, hi_res: bool) -> Option<Url> {
    if hi_res {
        if let Ok(srcset) = n.attr("srcset") {
            if let Some((_, p)) = srcset
                .split(',')
                .filter_map(|line| {
                    let (link, width) = line.trim().split_once(' ')?;
                    let width = width.trim().strip_suffix('w')?.parse::<u32>().ok()?;
                    Some((width, picture(link).ok()?))
                })
                .max_by_key(|(width, _)| *width)
            {
                return Some(p);
            }
        }
    }
    ["data-src", "src"]
        .iter()
        .find_map(|key| n.attr(key).ok().and_then(|s| picture(&s).ok()))
}

fn catalog() -> Result<Vec<Spotlight>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    // The archival desktop overlay's order corresponds to the adjacent image grid.
    let links = dom.all(".desktop-overlay a.overlay-link[href]")?;
    let covers = dom
        .require(".fb-element-type-image-grid")?
        .all("img.fb-element-type-image-grid__image")?;
    if links.len() != covers.len() || links.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (a, img) in links.iter().zip(covers.iter()) {
        let href = a.attr("href")?;
        let Some(id) = spotlight_id(&href) else {
            continue;
        };
        let month = a.text()?;
        if month.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        out.push(Spotlight {
            id,
            month,
            cover: image(img, false),
        });
    }
    if out.is_empty() {
        Err("parse_error")
    } else {
        Ok(out)
    }
}

fn url_for(id: &str) -> String {
    format!("{BASE}/{id}/")
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.all")?;
    let mut options = alloc::vec![("", all.as_str())];
    options.extend(YEARS.iter().map(|y| (*y, *y)));
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "year",
            &label(r, "filter.year")?,
            "search",
            &options,
        )],
    ))
}

fn display(id: &str, title: &str, cover: Option<&Url>) -> Value {
    let mut m = item(id, title, cover.map_or("", Url::as_str));
    m["url"] = json!(url_for(id));
    m["authors"] = json!(["The Variant"]);
    m["tags"] = json!(["Cosplay", "Photography"]);
    m["status"] = json!("completed");
    m
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let mut rows = catalog()?;
    if search {
        let args = &v["args"];
        let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        let key: String = q.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let selected = match args["filters"].get("year") {
            None => "",
            Some(x) => x
                .as_str()
                .filter(|y| y.is_empty() || YEARS.contains(y))
                .ok_or("invalid_request")?,
        };
        rows.retain(|r| {
            let match_year =
                selected.is_empty() || r.month.split_whitespace().last() == Some(selected);
            let id_key: String = r.id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            match_year
                && (r.month.to_lowercase().contains(&q)
                    || (!key.is_empty() && id_key.contains(&key)))
        });
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(|r| display(&r.id, &r.month, r.cover.as_ref()))
            .collect(),
        next,
    ))
}

struct Gallery {
    title: String,
    description: String,
    cover: Option<Url>,
    photos: Vec<Url>,
}

fn metadata(dom: &Node, key: &str) -> String {
    dom.one(&format!("meta[property='og:{key}']"))
        .and_then(|n| n.attr("content").ok())
        .unwrap_or_default()
}

fn load_gallery(id: &str) -> Result<Gallery> {
    if !valid_slug(id) {
        return Err("invalid_request");
    }
    let dom = Node::parse(&http(&url_for(id))?)?;
    let title = metadata(&dom, "title");
    let title = title
        .strip_suffix(" - The Variant")
        .filter(|s| !s.trim().is_empty())
        .ok_or("parse_error")?
        .trim()
        .to_string();
    let mut seen = BTreeSet::new();
    let mut photos = Vec::new();
    for img in dom.all("img.photoswipe-lightbox--image, img.fb-element-type-image-grid__image, img.fb-element-type-image__img-wrapper__img")? {
        let Some(u) = image(&img,true) else { continue };
        let path = u.path().trim_start_matches("/site/2YEML6/");
        let Some((file_id,name)) = path.split_once('/') else { continue };
        let lower = name.to_ascii_lowercase();
        // The footer repeats a common circular logo and some features show embedded screenshots.
        if ["variantcircle","screenshot"].iter().any(|p|lower.starts_with(p))
            || lower.contains("logo")
            || !seen.insert(file_id.to_string())
        {
            continue;
        }
        photos.push(u);
    }
    if photos.is_empty() {
        return Err("chapter_unavailable");
    }
    // Pixieset uses both headings and paragraphs for the interview body.
    let description: String = dom
        .all(".fb-element-type-text .text__text")?
        .iter()
        .filter_map(|n| n.text().ok())
        .max_by_key(|s| s.len())
        .unwrap_or_default()
        .chars()
        .take(1500)
        .collect();
    let cover = picture(&metadata(&dom, "image"))
        .ok()
        .or_else(|| photos.first().cloned());
    Ok(Gallery {
        title,
        description,
        cover,
        photos,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let g = load_gallery(id)?;
    let mut m = display(id, &g.title, g.cover.as_ref());
    m["description"] = json!(g.description);
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let g = load_gallery(id)?;
    Ok(alloc::vec![C {
        id: format!("spotlight:{id}"),
        title: g.title,
        url: url_for(id),
        order: 0,
        count: Some(g.photos.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix("spotlight:")
        .ok_or("invalid_request")?;
    let g = load_gallery(id)?;
    Ok(g.photos
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
