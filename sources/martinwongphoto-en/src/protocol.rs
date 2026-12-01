const ARCHIVE: &str = "https://www.martinwongphoto.com/cosplay-photography/";
const PORTFOLIO: &str = "https://www.martinwongphoto.com/portfolio/cosplay/";

// The campaign section mixes cosplay with esports articles and video-only
// posts. These public entries have their own still galleries on the site.
const PHOTO_PROJECTS: &[&str] = &[
    "we-surprised-cosplayers-with-a-giant-billboard-at-anime-expo-2026",
    "nikon-s-first-comic-con-booth-free-camera-rental-cosplay-photo-walk",
    "team-liquid-x-naruto-collection-photoshoot-with-king-vader-~believe-it",
    "league-of-legends-champion-designer-cosplays-his-own-creation-viego-cosplay-photoshoot",
    "valorant-viper-cosplay-photoshoot-with-valkyrae-and-stellachuu",
];

struct Album {
    key: String,
    title: String,
    cover: Url,
    description: String,
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.martinwongphoto.com"
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(BASE, raw)?.as_str())?;
    if !url.path().starts_with("/img/") || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn album_url(id: &str) -> Result<String> {
    if id == "portfolio" {
        Ok(PORTFOLIO.into())
    } else if PHOTO_PROJECTS.contains(&id) {
        Ok(format!("{BASE}/post/{id}/"))
    } else {
        Err("invalid_request")
    }
}

fn catalog() -> Result<Vec<Album>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let portfolio = dom.require("section[aria-labelledby='gal-h']")?;
    let mut rows = alloc::vec![Album {
        key: "portfolio".into(),
        title: portfolio.require("h2")?.text()?,
        cover: picture(&portfolio.require("img[src]")?.attr("src")?)?,
        description: String::new(),
    }];
    for card in dom.all(".cos-cards .cos-card")? {
        let a = card.require("a[href]")?;
        let link = a.attr("href")?;
        let Some(key) = link
            .strip_prefix("/post/")
            .and_then(|p| p.strip_suffix('/'))
            .filter(|p| PHOTO_PROJECTS.contains(p))
        else {
            continue;
        };
        rows.push(Album {
            key: key.into(),
            title: a.require("h3")?.text()?,
            cover: picture(&a.require("img[src]")?.attr("src")?)?,
            description: card
                .one("p")
                .and_then(|p| p.text().ok())
                .unwrap_or_default(),
        });
    }
    Ok(rows)
}

fn project(a: &Album) -> Value {
    let mut out = item(&a.key, &a.title, a.cover.as_str());
    out["authors"] = json!(["Martin Wong"]);
    out["url"] = json!(album_url(&a.key).ok());
    out["description"] = json!(a.description);
    out["status"] = json!("completed");
    out
}

fn home(r: &[u8]) -> Result<Value> {
    let rows = catalog()?;
    let selected = rows.first().ok_or("parse_error")?;
    Ok(
        json!({"sections":[{"id":"portfolio","title":label(r,"listing.portfolio")?,"kind":"mangaList","listingId":"portfolio","items":[project(selected)]}]}),
    )
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"archive","listing.archive")?,listing(r,"portfolio","listing.portfolio")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    let original = label(r, "filter.original")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "order",
            &label(r, "filter.order")?,
            "search",
            &[("", &original), ("reverse", &reverse)]
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let page = pg(v)?;
    let mut albums = catalog()?;
    if search {
        let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        albums.retain(|a| a.title.to_lowercase().contains(&q) || "martin wong".contains(&q));
        if port_support::filter(args, "order", &[("", ""), ("reverse", "")])? == "reverse" {
            albums.reverse();
        }
    } else if args["listingId"].as_str() == Some("portfolio") {
        albums.truncate(1);
    }
    Ok(list_out(
        if page == 1 {
            albums.iter().map(project).collect()
        } else {
            Vec::new()
        },
        None,
    ))
}

fn gallery(id: &str) -> Result<(String, Vec<Url>)> {
    let dom = Node::parse(&http(&album_url(id)?)?)?;
    let title = if id == "portfolio" {
        "Cosplay Portfolio".into()
    } else {
        dom.require("main h1")?.text()?
    };
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    for img in dom.all("main .jg-i img[src]")? {
        let url = picture(&img.attr("src")?)?;
        if seen.insert(url.clone()) {
            images.push(url);
        }
    }
    if images.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok((title, images))
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (title, pages) = gallery(id)?;
    Ok(project(&Album {
        key: id.into(),
        title,
        cover: pages[0].clone(),
        description: String::new(),
    }))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (title, pages) = gallery(id)?;
    Ok(alloc::vec![C {
        id: format!("album:{id}"),
        title,
        url: album_url(id)?,
        order: 0,
        count: Some(pages.len())
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("album:").ok_or("invalid_request")?;
    let (_, urls) = gallery(id)?;
    Ok(urls
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
