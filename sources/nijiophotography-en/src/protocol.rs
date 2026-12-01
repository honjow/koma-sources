const PORTFOLIO: &str = "https://www.nijiophotography.com/portfolio.php";
const ORDER: &[(&str, &str)] = &[("", "filter.site"), ("reverse", "filter.reverse")];
const ORIENTATION: &[(&str, &str)] = &[
    ("", "filter.any"),
    ("portrait", "filter.portrait"),
    ("landscape", "filter.landscape"),
];
const PAGE_SIZE: usize = 9;

struct Photo {
    original: Url,
    thumbnail: Url,
    caption: String,
    orientation: &'static str,
}
struct Gallery {
    id: String,
    title: String,
    photos: Vec<Photo>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.nijiophotography.com"
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if (u.path().starts_with("/portfolio/") || u.path().starts_with("/assets/portfolio/"))
        && is_picture(&u)
        && u.fragment().is_none()
    {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn choice(r: &[u8], id: &str, opts: &[(&str, &str)]) -> Result<Value> {
    let labels: Vec<(&str, String)> = opts
        .iter()
        .map(|(value, key)| label(r, key).map(|l| (*value, l)))
        .collect::<Result<_>>()?;
    let options: Vec<_> = labels
        .iter()
        .map(|(value, l)| (*value, l.as_str()))
        .collect();
    Ok(port_support::select(
        id,
        &label(r, &format!("filter.{id}"))?,
        "search",
        &options,
    ))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        alloc::vec![
            choice(r, "orientation", ORIENTATION)?,
            choice(r, "order", ORDER)?
        ],
    ))
}

fn stable_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 95
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn collection() -> Result<Vec<Gallery>> {
    let raw = http(PORTFOLIO)?;
    let dom = Node::parse(&raw)?;
    let grid = dom.require("#portfolioGrid")?;
    let mut galleries: Vec<Gallery> = Vec::new();
    let mut seen = BTreeSet::new();
    for tile in grid.all("button.nx-work-image")? {
        let Some(img) = tile.one("img") else { continue };
        let full = picture(&img.attr("src")?)?;
        let Some(base) = full
            .path_segments()
            .and_then(|mut p| p.next_back())
            .and_then(|n| {
                n.rsplit_once('.')
                    .map(|(stem, _)| stem.to_ascii_lowercase())
            })
        else {
            continue;
        };
        if !stable_id(&base) || !seen.insert(full.clone()) {
            continue;
        }
        let title = text(&tile, ".nx-work-caption span");
        if title.is_empty() {
            continue;
        }
        // These portfolio images share a named subject and the same original-file prefix.
        let (id, name) = if base.starts_with("soraka-") {
            ("soraka", "Soraka")
        } else if base.starts_with("dreanaruto-") {
            ("naruto", "Naruto")
        } else if base.starts_with("haivanohwaitnoitskatt-") {
            ("character-portrait", "Character cosplay portrait")
        } else {
            (base.as_str(), title.as_str())
        };
        let dims = (
            img.attr("width").ok().and_then(|x| x.parse::<u32>().ok()),
            img.attr("height").ok().and_then(|x| x.parse::<u32>().ok()),
        );
        let orientation = match dims {
            (Some(w), Some(h)) if h > w => "portrait",
            (Some(w), Some(h)) if w > h => "landscape",
            _ => "",
        };
        let preview = tile
            .one("source[type='image/webp']")
            .and_then(|n| n.attr("srcset").ok())
            .and_then(|src| {
                src.split(',')
                    .next()
                    .and_then(|field| field.split_whitespace().next())
                    .and_then(|u| picture(u).ok())
            })
            .unwrap_or_else(|| full.clone());
        let p = Photo {
            original: full,
            thumbnail: preview,
            caption: img.attr("alt").unwrap_or_default(),
            orientation,
        };
        if let Some(g) = galleries.iter_mut().find(|g| g.id == id) {
            g.photos.push(p);
        } else {
            galleries.push(Gallery {
                id: id.into(),
                title: name.into(),
                photos: alloc::vec![p],
            });
        }
    }
    if galleries.is_empty() {
        Err("parse_error")
    } else {
        Ok(galleries)
    }
}

fn display(g: &Gallery, orientation: &str) -> Value {
    let cover = g
        .photos
        .iter()
        .find(|p| orientation.is_empty() || p.orientation == orientation)
        .unwrap_or(&g.photos[0]);
    let mut v = item(&g.id, &g.title, cover.thumbnail.as_str());
    v["url"] = json!(PORTFOLIO);
    v["authors"] = json!(["Nijio Photography"]);
    v["tags"] = json!(["Cosplay", "Photography"]);
    v["status"] = json!("completed");
    v
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let orientation = if search {
        port_support::filter(args, "orientation", ORIENTATION)?
    } else {
        ""
    };
    let order = if search {
        port_support::filter(args, "order", ORDER)?
    } else {
        ""
    };
    let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let mut groups = collection()?;
    if search {
        groups.retain(|g| {
            let match_title = g.title.to_lowercase().contains(&q);
            g.photos.iter().any(|p| {
                (orientation.is_empty() || p.orientation == orientation)
                    && (match_title || p.caption.to_lowercase().contains(&q))
            })
        });
        if order == "reverse" {
            groups.reverse();
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (groups.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        groups
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(|g| display(g, orientation))
            .collect(),
        next,
    ))
}

fn gallery(id: &str) -> Result<Gallery> {
    if !stable_id(id) {
        return Err("invalid_request");
    }
    collection()?
        .into_iter()
        .find(|g| g.id == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let g = gallery(args_id(v, "mangaId")?)?;
    let mut v = display(&g, "");
    v["description"] = json!(g
        .photos
        .iter()
        .filter(|p| !p.caption.is_empty())
        .map(|p| p.caption.as_str())
        .collect::<Vec<_>>()
        .join("\n"));
    Ok(v)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let g = gallery(args_id(v, "mangaId")?)?;
    Ok(alloc::vec![C {
        id: format!("portfolio:{}", g.id),
        title: g.title,
        url: PORTFOLIO.into(),
        order: 0,
        count: Some(g.photos.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let g = gallery(id.strip_prefix("portfolio:").ok_or("invalid_request")?)?;
    Ok(g.photos
        .iter()
        .enumerate()
        .map(|(i, p)| page_value(id, &i.to_string(), i, p.original.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
