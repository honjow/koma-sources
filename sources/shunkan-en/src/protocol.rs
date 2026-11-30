const ORDER: &[(&str, &str)] = &[("", "site"), ("reverse", "reverse")];
const GALLERIES: [(&str, &str, &str, &str); 3] = [
    (
        "superheroes",
        "Superheroes & Cosplay I",
        "/superheroes.html",
        "/images/slides/cosplay-001.jpg",
    ),
    (
        "cosplay",
        "Superheroes & Cosplay II",
        "/Cosplay.html",
        "/images/slides/cosplay-013.jpg",
    ),
    (
        "sdcc",
        "Superheroes & Cosplay III",
        "/SDCC.html",
        "/images/slides/cosplay-025.jpg",
    ),
];
const PAGE_SIZE: usize = 2;

struct Photo {
    caption: String,
    url: Url,
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.shunkan.org"
}

fn picture(raw: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, raw)?.as_str())?;
    if (u.path().starts_with("/images/slides_large/") || u.path().starts_with("/images/slides/"))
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

fn filters(r: &[u8]) -> Result<Value> {
    let any = label(r, "filter.any")?;
    let forward = label(r, "filter.site")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![
            port_support::select(
                "gallery",
                &label(r, "filter.gallery")?,
                "search",
                &[
                    ("", &any),
                    ("superheroes", GALLERIES[0].1),
                    ("cosplay", GALLERIES[1].1),
                    ("sdcc", GALLERIES[2].1)
                ]
            ),
            port_support::select(
                "order",
                &label(r, "filter.order")?,
                "search",
                &[("", &forward), ("reverse", &reverse)]
            )
        ],
    ))
}

fn photos(path: &str) -> Result<Vec<Photo>> {
    let root = Node::parse(&http(&format!("{BASE}{path}"))?)?;
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    for a in root.all("li.work-item a.work-lightbox-link[href]")? {
        if let Ok(u) = a.attr("href").and_then(|s| picture(&s)) {
            if seen.insert(u.clone()) {
                let caption = text(&a, ".work-title");
                images.push(Photo { caption, url: u });
            }
        }
    }
    if images.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(images)
}

fn display(id: &str, title: &str, path: &str, thumbnail: &str) -> Value {
    let mut v = item(id, title, &format!("{BASE}{thumbnail}"));
    v["url"] = json!(format!("{BASE}{path}"));
    v["authors"] = json!(["Frank Duenzl"]);
    v["tags"] = json!(["Cosplay", "Photography"]);
    v["status"] = json!("completed");
    v
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let gallery = if search {
        port_support::filter(
            args,
            "gallery",
            &[
                ("", "any"),
                ("superheroes", "I"),
                ("cosplay", "II"),
                ("sdcc", "III"),
            ],
        )?
    } else {
        ""
    };
    let order = if search {
        port_support::filter(args, "order", ORDER)?
    } else {
        ""
    };
    let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let mut matches = Vec::new();
    for (id, title, path, thumb) in GALLERIES {
        if !gallery.is_empty() && gallery != id {
            continue;
        }
        if search
            && !q.is_empty()
            && !title.to_lowercase().contains(&q)
            && !photos(path)?
                .iter()
                .any(|p| p.caption.to_lowercase().contains(&q))
        {
            continue;
        }
        matches.push(display(id, title, path, thumb));
    }
    if order == "reverse" {
        matches.reverse();
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (matches.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        matches.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn gallery(id: &str) -> Result<(&'static str, &'static str, &'static str, &'static str)> {
    GALLERIES.into_iter().find(|r| r.0 == id).ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let (id, title, path, thumbnail) = gallery(args_id(v, "mangaId")?)?;
    let mut result = display(id, title, path, thumbnail);
    let captions: Vec<_> = photos(path)?
        .into_iter()
        .filter_map(|p| (!p.caption.is_empty()).then_some(p.caption))
        .collect();
    result["description"] = json!(captions.join("\n"));
    Ok(result)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let (id, title, path, _) = gallery(args_id(v, "mangaId")?)?;
    Ok(alloc::vec![C {
        id: format!("gallery:{id}"),
        title: title.into(),
        url: format!("{BASE}{path}"),
        order: 0,
        count: Some(photos(path)?.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, _, path, _) = gallery(id.strip_prefix("gallery:").ok_or("invalid_request")?)?;
    Ok(photos(path)?
        .into_iter()
        .enumerate()
        .map(|(i, p)| page_value(id, &i.to_string(), i, p.url.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
