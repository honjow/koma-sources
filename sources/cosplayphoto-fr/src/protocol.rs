const PORTFOLIO: &str = "/portfolio";
const AUTHOR: &str = "Fabrice Fiorucci";
const GALLERY_PATH: &str = "/assets/portfolio/gallery/";
const COVER_PATH: &str = "/assets/comics/covers-n1/";

fn allowed_image_host(host: &str) -> bool {
    host == "cosplay.photo"
}

fn asset(s: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, s).ok()?;
    let p = u.path();
    if !(p.starts_with(GALLERY_PATH) || p.starts_with(COVER_PATH))
        || u.query().is_some()
        || u.fragment().is_some()
        || !is_picture(&u)
    {
        return None;
    }
    image_url(u.as_str()).ok()
}

#[derive(Clone, Copy)]
enum Collection {
    Portfolio,
    Covers,
}

impl Collection {
    fn get(id: &str) -> Result<Self> {
        match id {
            "portfolio" => Ok(Self::Portfolio),
            "issue-1" => Ok(Self::Covers),
            _ => Err("invalid_request"),
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Portfolio => "portfolio",
            Self::Covers => "issue-1",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Portfolio => "Le portfolio",
            Self::Covers => "COSPLAY.PHOTO — N° 1",
        }
    }
    fn path(self) -> &'static str {
        match self {
            Self::Portfolio => PORTFOLIO,
            Self::Covers => "/",
        }
    }
    fn selector(self) -> &'static str {
        match self {
            Self::Portfolio => ".pf-tile-pf picture img",
            Self::Covers => "#cp-carousel-slides img",
        }
    }
    fn description(self) -> &'static str {
        match self {
            Self::Portfolio => "Sélection de portraits cosplay prise en convention et en studio.",
            Self::Covers => "Galerie publique des six couvertures du premier numéro.",
        }
    }
}

struct Photo {
    url: String,
    alt: String,
}

fn gallery(collection: Collection, only_favorites: bool) -> Result<Vec<Photo>> {
    let root = Node::parse(&http(&format!("{BASE}{}", collection.path()))?)?;
    let selector = if only_favorites {
        ".pf-tile-fav picture img"
    } else {
        collection.selector()
    };
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    for node in root.all(selector)? {
        let Some(url) = node
            .attr("data-src")
            .ok()
            .and_then(|s| asset(&s))
            .or_else(|| node.attr("src").ok().and_then(|s| asset(&s)))
        else {
            continue;
        };
        let url = url.to_string();
        if seen.insert(url.clone()) {
            images.push(Photo {
                url,
                alt: node.attr("alt").unwrap_or_default(),
            });
        }
    }
    if images.len() < 2 {
        return Err("chapter_unavailable");
    }
    Ok(images)
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut a = listing(r, "popular", "filter.featured")?;
    let mut b = listing(r, "latest", "filter.covers")?;
    for entry in [&mut a, &mut b] {
        entry["supportsPaging"] = json!(false);
    }
    Ok(json!({"listings":[a,b]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "collection",
            "filter.collection",
            &[
                ("", "filter.all"),
                ("favorites", "filter.featured"),
                ("issue-1", "filter.covers"),
            ],
        )?],
    ))
}

fn projection(c: Collection, photos: &[Photo]) -> Value {
    let mut m = item(c.id(), c.title(), &photos[0].url);
    m["authors"] = json!([AUTHOR]);
    m["tags"] = json!(["Cosplay", "Photographie"]);
    m["status"] = json!("completed");
    m["description"] = json!(c.description());
    m["url"] = json!(format!("{BASE}{}", c.path()));
    m
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? != 1 {
        return Ok(list_out(Vec::new(), None));
    }
    let selection = if search {
        filter_value(v, "collection", &["favorites", "issue-1"])?
    } else {
        match v["args"]["listingId"].as_str() {
            Some("latest") => "issue-1",
            None | Some("popular") => "favorites",
            _ => return Err("invalid_request"),
        }
    };
    let query = if search {
        search_term(v)
    } else {
        String::new()
    };
    let collections = match selection {
        "favorites" => &[Collection::Portfolio][..],
        "issue-1" => &[Collection::Covers][..],
        _ => &[Collection::Portfolio, Collection::Covers][..],
    };
    let mut rows = Vec::new();
    for &c in collections {
        let photos = gallery(c, selection == "favorites")?;
        if c.title().to_lowercase().contains(&query)
            || photos.iter().any(|p| p.alt.to_lowercase().contains(&query))
        {
            rows.push(projection(c, &photos));
        }
    }
    Ok(list_out(rows, None))
}

fn details(v: &Value) -> Result<Value> {
    let c = Collection::get(args_id(v, "mangaId")?)?;
    Ok(projection(c, &gallery(c, false)?))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let c = Collection::get(args_id(v, "mangaId")?)?;
    let photos = gallery(c, false)?;
    Ok(vec![C {
        id: c.id().to_string(),
        title: c.title().to_string(),
        url: format!("{BASE}{}", c.path()),
        order: 0,
        count: Some(photos.len()),
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    Ok(gallery(Collection::get(id)?, false)?
        .iter()
        .enumerate()
        .map(|(i, p)| page_value(id, &(i + 1).to_string(), i, &p.url))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    // Require a real absolute image URL from the public editorial paths.
    let input = args_id(v, "url")?;
    let url = image_url(input)?;
    let url = asset(url.as_str()).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
