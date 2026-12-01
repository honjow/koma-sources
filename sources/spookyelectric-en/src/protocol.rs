const ARCHIVE: &str = "https://epii.info/anime/";
const PAGE_SIZE: usize = 12;

struct Album {
    id: String,
    title: String,
}

struct Group {
    key: String,
    anchor: Option<String>,
    title: String,
    images: Vec<Url>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "epii.info"
}

fn segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 140
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn valid_id(id: &str) -> bool {
    id.split_once('/').is_some_and(|(year, name)| {
        year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()) && segment(name)
    })
}

fn album_url(id: &str) -> String {
    format!("{ARCHIVE}{id}/")
}

fn album_id(url: &Url) -> Result<&str> {
    url.path()
        .strip_prefix("/anime/")
        .and_then(|s| s.strip_suffix('/'))
        .filter(|s| valid_id(s))
        .ok_or("invalid_request")
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(ARCHIVE, raw)?.as_str())?;
    if !url.path().starts_with("/anime/") || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn directory() -> Result<Vec<Album>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut albums = Vec::new();
    for node in dom.all("article .listnav li > a[href^='/anime/'][title]")? {
        let url = port_support::absolute(BASE, &node.attr("href")?)?;
        if url.fragment().is_some() {
            continue;
        }
        let id = album_id(&url)?;
        let title = node.text()?;
        if !title.is_empty() && seen.insert(id.to_string()) {
            albums.push(Album {
                id: id.into(),
                title,
            });
        }
    }
    if albums.is_empty() {
        Err("parse_error")
    } else {
        Ok(albums)
    }
}

fn project(album: &Album, cover: &str) -> Value {
    let mut out = item(&album.id, &album.title, cover);
    out["url"] = json!(album_url(&album.id));
    out["authors"] = json!(["SpookyElectric"]);
    out["tags"] = json!(["Cosplay photography"]);
    out["status"] = json!("completed");
    out
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.all")?;
    let years = [
        "2019", "2017", "2016", "2015", "2014", "2013", "2012", "2011", "2010", "2009", "2008",
        "2007", "2006", "2005",
    ];
    let mut options = alloc::vec![("", all.as_str())];
    options.extend(years.into_iter().map(|y| (y, y)));
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "year",
            &label(r, "filter.year")?,
            "search",
            &options
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let mut albums = directory()?;
    if search {
        let year = match args["filters"]["year"].as_str() {
            None | Some("") => "",
            Some(y) if y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()) => y,
            _ => return Err("invalid_request"),
        };
        let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        albums.retain(|a| a.id.starts_with(year) && a.title.to_lowercase().contains(&query));
    } else if !matches!(args["listingId"].as_str(), None | Some("archive")) {
        return Err("invalid_request");
    }
    let start = (page - 1) * PAGE_SIZE;
    // The text-only index exposes no cover image. A URI fragment asks the host to resolve
    // the actual first photo on demand instead of fetching every album during browsing.
    Ok(list_out(
        albums
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(|a| project(a, &format!("{}#koma-cover", album_url(&a.id))))
            .collect(),
        (albums.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn full(id: &str) -> Result<(Album, String, Vec<Group>)> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let dom = Node::parse(&http(&album_url(id))?)?;
    let article = dom.require("article")?;
    let title = article.require("hgroup h1")?.text()?;
    let date = article
        .one("hgroup h2")
        .and_then(|p| p.text().ok())
        .unwrap_or_default();
    let expected = format!("/anime/{id}/");
    let mut groups = Vec::new();
    let mut keys = BTreeSet::new();
    for sec in article.all("section.photoset")? {
        let mut images = Vec::new();
        let mut seen = BTreeSet::new();
        let anchor = sec.attr("id").ok().filter(|s| segment(s));
        for a in sec.all("ul.slides a[title='image'][href]")? {
            let img = picture(&a.attr("href")?)?;
            if !img.path().starts_with(&expected) || !seen.insert(img.clone()) {
                return Err("parse_error");
            }
            images.push(img);
        }
        if !images.is_empty() {
            // Some archived albums have multiple photo sections without HTML IDs.
            let key = anchor
                .clone()
                .unwrap_or_else(|| format!("part-{}", groups.len() + 1));
            if !keys.insert(key.clone()) {
                return Err("parse_error");
            }
            let group = sec
                .one("hgroup h1")
                .or_else(|| sec.one("h1"))
                .and_then(|p| p.text().ok())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| title.clone());
            groups.push(Group {
                key,
                anchor,
                title: group,
                images,
            });
        }
    }
    if title.is_empty() || groups.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok((
            Album {
                id: id.into(),
                title,
            },
            date,
            groups,
        ))
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (album, date, groups) = full(id)?;
    let mut out = project(&album, groups[0].images[0].as_str());
    out["description"] = json!(date);
    Ok(out)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (_, _, groups) = full(id)?;
    Ok(groups
        .iter()
        .enumerate()
        .map(|(i, g)| C {
            id: format!("photos:{id}:{}", g.key),
            title: g.title.clone(),
            url: g.anchor.as_ref().map_or_else(
                || album_url(id),
                |anchor| format!("{}#{anchor}", album_url(id)),
            ),
            order: i,
            count: Some(g.images.len()),
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (id, key) = chapter
        .strip_prefix("photos:")
        .and_then(|s| s.split_once(':'))
        .filter(|(_, key)| segment(key))
        .ok_or("invalid_request")?;
    let (_, _, groups) = full(id)?;
    let group = groups
        .iter()
        .find(|g| g.key == key)
        .ok_or("chapter_unavailable")?;
    Ok(group
        .images
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let url = image_url(raw)?;
    if url.fragment() == Some("koma-cover") && url.query().is_none() {
        let id = album_id(&url)?;
        let (_, _, groups) = full(id)?;
        return Ok(json!({"url":groups[0].images[0].as_str(),"headers":image_headers()}));
    }
    let url = picture(raw)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
