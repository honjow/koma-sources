const ARCHIVE: &str = "https://www.ghostgirlproductions.com/portfolio";
const WORK: &str = "ghostgirl:gallery:";
const CHAPTER: &str = "ghostgirl:album:";
const ASSET_PREFIX: &str = "/content/v1/6816409ec6cec008b3d66769/";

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
            &[("", "filter.default"), ("reverse", "filter.alt")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "images.squarespace-cdn.com"
}

#[derive(Clone, Copy)]
struct Gallery {
    slug: &'static str,
    title: &'static str,
    description: &'static str,
}

const GALLERIES: &[Gallery] = &[
    Gallery {
        slug: "cosplay-photography",
        title: "Cosplay",
        description: "Whitney Curry’s cosplay portrait photography portfolio.",
    },
    Gallery {
        slug: "event-portfolio",
        title: "Cosplay Competitions",
        description: "Cosplay stage and competition photography, including Otakon, Fan Expo, and Castle Point Anime Convention.",
    },
];

impl Gallery {
    fn url(self) -> String {
        format!("{BASE}/{}", self.slug)
    }
}

fn gallery(id: &str, prefix: &str) -> Result<Gallery> {
    let slug = id.strip_prefix(prefix).ok_or("invalid_request")?;
    GALLERIES
        .iter()
        .copied()
        .find(|g| g.slug == slug)
        .ok_or("invalid_request")
}

fn photo(raw: &str) -> Option<Url> {
    let mut u = image_url(raw).ok()?;
    if !is_picture(&u) || !u.path().starts_with(ASSET_PREFIX) || u.fragment().is_some() {
        return None;
    }
    u.set_query(None);
    Some(u)
}

fn thumbnail(image: &Url) -> String {
    let mut u = image.clone();
    u.set_query(Some("format=750w"));
    u.to_string()
}

fn row(g: Gallery, cover: &str) -> Value {
    let mut v = item(&format!("{WORK}{}", g.slug), g.title, cover);
    v["url"] = json!(g.url());
    v["authors"] = json!(["Whitney Curry"]);
    v["status"] = json!("completed");
    v["description"] = json!(g.description);
    v["tags"] = json!(["Cosplay", "Photography"]);
    v
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let reverse = search && filter_value(v, "order", &["reverse"])? == "reverse";
    if pg(v)? > 1 {
        return Ok(list_out(Vec::new(), None));
    }
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut rows = Vec::new();
    for &g in GALLERIES {
        if !g.title.to_lowercase().contains(&q) && !g.description.to_lowercase().contains(&q) {
            continue;
        }
        let selector = format!("main a[href='/{}'] img[data-src]", g.slug);
        let Some(cover) = photo(&attr(&doc, &selector, "data-src")) else {
            continue;
        };
        rows.push(row(g, &thumbnail(&cover)));
    }
    if reverse {
        rows.reverse();
    }
    Ok(list_out(rows, None))
}

fn photos(g: Gallery) -> Result<Vec<Url>> {
    let doc = Node::parse(&http(&g.url())?)?;
    let mut seen = BTreeSet::new();
    // Squarespace repeats the same photos in the thumbnail rail; the
    // slideshow figures alone give the portfolio's primary ordering.
    Ok(doc
        .all("main section.gallery-section figure.gallery-slideshow-item img[data-src]")?
        .into_iter()
        .filter_map(|n| photo(&n.attr("data-src").ok()?))
        .filter(|u| seen.insert(u.to_string()))
        .collect())
}

fn details(v: &Value) -> Result<Value> {
    let g = gallery(args_id(v, "mangaId")?, WORK)?;
    let photos = photos(g)?;
    let first = photos.first().ok_or("chapter_unavailable")?;
    Ok(row(g, &thumbnail(first)))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let g = gallery(args_id(v, "mangaId")?, WORK)?;
    let count = photos(g)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{}", g.slug),
        title: g.title.into(),
        url: g.url(),
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let g = gallery(chapter, CHAPTER)?;
    Ok(photos(g)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let u = photo(raw).ok_or("invalid_request")?;
    if u.as_str() != raw && thumbnail(&u) != raw {
        return Err("invalid_request");
    }
    Ok(json!({"url":raw,"headers":image_headers()}))
}
