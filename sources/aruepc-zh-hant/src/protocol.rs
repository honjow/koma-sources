const ARCHIVE: &str = "https://aruepc.github.io/aruepc_officesite/";
const SITE_PATH: &str = "/aruepc_officesite/";
const PAGE_SIZE: usize = 10;

struct Preview {
    id: String,
    title: String,
    cover: Url,
    description: String,
    genre: String,
}

fn allowed_image_host(host: &str) -> bool {
    host == "aruepc.github.io"
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(ARCHIVE, raw)?.as_str())?;
    if !url.path().starts_with("/aruepc_officesite/image/")
        || !is_picture(&url)
        || url.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn work_url(id: &str) -> String {
    format!("{ARCHIVE}{id}.html")
}

fn directory() -> Result<Vec<Preview>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for card in dom.all("#COMIC .comic")? {
        let link = card.require(".comic_detail a[href]")?;
        let url = port_support::absolute(ARCHIVE, &link.attr("href")?)?;
        if url.scheme() != "https"
            || url.host_str() != Some("aruepc.github.io")
            || url.query().is_some()
        {
            // Links to paid editions belong to the author's external publishers.
            continue;
        }
        let id = url
            .path()
            .strip_prefix(SITE_PATH)
            .and_then(|s| s.strip_suffix(".html"))
            .filter(|s| valid_id(s))
            .ok_or("parse_error")?;
        if !seen.insert(id.to_string()) {
            continue;
        }
        let intro = card.require(".comic_intro_main")?;
        let title = intro.require(".comic_title")?.text()?;
        if title.is_empty() {
            return Err("parse_error");
        }
        items.push(Preview {
            id: id.into(),
            title,
            cover: picture(&card.require(".comic_pic img[src]")?.attr("src")?)?,
            description: intro.require("p")?.text()?,
            genre: intro.require("span")?.text()?,
        });
    }
    if items.is_empty() {
        Err("parse_error")
    } else {
        Ok(items)
    }
}

fn project(p: &Preview) -> Value {
    let mut out = item(&p.id, &p.title, p.cover.as_str());
    out["url"] = json!(work_url(&p.id));
    out["description"] = json!(&p.description);
    out["authors"] = json!(["阿盧EPC"]);
    out["tags"] = json!([&p.genre, "公開試閱"]);
    out
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({
        "listings": [
            listing(r, "archive", "listing.archive")?,
            listing(r, "bl", "listing.bl")?,
            listing(r, "gl", "listing.gl")?
        ]
    }))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.all")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "genre",
            &label(r, "filter.genre")?,
            "search",
            &[("", &all), ("bl", "BL"), ("gl", "GL")]
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let mut items = directory()?;
    if search {
        let genre = match args["filters"]["genre"].as_str() {
            None | Some("") => "",
            Some("bl") => "BL",
            Some("gl") => "GL",
            _ => return Err("invalid_request"),
        };
        let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        items.retain(|p| {
            p.genre.contains(genre)
                && (p.title.to_lowercase().contains(&query) || "阿盧epc aruepc".contains(&query))
        });
    } else {
        let genre = match args["listingId"].as_str() {
            None | Some("" | "archive") => "",
            Some("bl") => "BL",
            Some("gl") => "GL",
            _ => return Err("invalid_request"),
        };
        if !genre.is_empty() {
            items.retain(|p| p.genre.contains(genre));
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    Ok(list_out(
        items
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(project)
            .collect(),
        (items.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    if !valid_id(id) {
        return Err("invalid_request");
    }
    directory()?
        .iter()
        .find(|p| p.id == id)
        .map(project)
        .ok_or("not_found")
}

fn full(id: &str) -> Result<Vec<Url>> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let dom = Node::parse(&http(&work_url(id))?)?;
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for n in dom.all("main .page img[src]")? {
        let url = picture(&n.attr("src")?)?;
        if !seen.insert(url.clone()) {
            return Err("parse_error");
        }
        pages.push(url);
    }
    if pages.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok(pages)
    }
}

fn chapters(r: &[u8], v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let pages = full(id)?;
    Ok(alloc::vec![C {
        id: format!("preview:{id}"),
        title: label(r, "chapter.preview")?,
        url: work_url(id),
        order: 0,
        count: Some(pages.len())
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("preview:").ok_or("invalid_request")?;
    let pages = full(id)?;
    Ok(pages
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
