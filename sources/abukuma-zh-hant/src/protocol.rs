const ARCHIVE: &str = "https://wunau.com/abukuma";
const DELIVERY: &str = "/hDds-xrI_-W2T0lupSRasw/";
const PAGE_SIZE: usize = 12;

struct Comic {
    id: String,
    title: String,
    cover: Url,
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "framerusercontent.com" | "imagedelivery.net")
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(raw)?;
    if url.fragment().is_some() {
        return Err("invalid_request");
    }
    let path = url.path();
    match url.host_str() {
        Some("framerusercontent.com")
            if path.starts_with("/images/")
                && [".jpg", ".png", ".webp"].iter().any(|s| path.ends_with(s)) =>
        {
            Ok(url)
        }
        Some("imagedelivery.net")
            if path
                .strip_prefix(DELIVERY)
                .and_then(|s| s.strip_suffix("/detail"))
                .is_some_and(|s| {
                    s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
                })
                && url.query().is_none() =>
        {
            Ok(url)
        }
        _ => Err("invalid_request"),
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 180
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'%' | b'-' | b'_'))
        && !id.contains("%2F")
        && !id.contains("%2f")
        && !id.contains("%5C")
        && !id.contains("%5c")
}

fn work_url(id: &str) -> String {
    format!("{ARCHIVE}/{id}")
}

fn directory(featured: bool) -> Result<Vec<Comic>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let selector = if featured {
        "a[data-framer-name='精選作品卡']"
    } else {
        "a[data-framer-name='作品卡片｜封面與標題']"
    };
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for card in dom.all(selector)? {
        let mut paragraphs = card.all("p")?.into_iter();
        if paragraphs.next().and_then(|p| p.text().ok()).as_deref() != Some("漫畫") {
            continue;
        }
        let title = paragraphs.next().ok_or("parse_error")?.text()?;
        let target = port_support::absolute(BASE, &card.attr("href")?)?;
        let id = target
            .path()
            .strip_prefix("/abukuma/")
            .filter(|s| valid_id(s))
            .ok_or("parse_error")?;
        if target.scheme() != "https" || target.host_str() != Some("wunau.com") || title.is_empty()
        {
            return Err("parse_error");
        }
        if seen.insert(id.to_string()) {
            let cover = picture(&card.require("img[src]")?.attr("src")?)?;
            items.push(Comic {
                id: id.into(),
                title,
                cover,
            });
        }
    }
    if items.is_empty() {
        Err("parse_error")
    } else {
        Ok(items)
    }
}

fn project(comic: &Comic) -> Value {
    let mut out = item(&comic.id, &comic.title, comic.cover.as_str());
    out["url"] = json!(work_url(&comic.id));
    out["authors"] = json!(["WÜNAU"]);
    out["tags"] = json!(["漫畫", "阿布熊"]);
    out["status"] = json!("completed");
    out
}

fn home(r: &[u8]) -> Result<Value> {
    let items: Vec<Value> = directory(true)?.iter().map(project).collect();
    Ok(json!({
        "sections": [{
            "id": "featured",
            "title": label(r, "listing.featured")?,
            "kind": "mangaList",
            "listingId": "featured",
            "items": items
        }]
    }))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"archive","listing.archive")?,listing(r,"featured","listing.featured")?]}),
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
    let featured = if search {
        false
    } else {
        match args["listingId"].as_str() {
            None | Some("archive") => false,
            Some("featured") => true,
            _ => return Err("invalid_request"),
        }
    };
    let mut comics = directory(featured)?;
    if search {
        let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        comics.retain(|c| {
            c.title.to_lowercase().contains(&query) || "阿布熊 abukuma wünau".contains(&query)
        });
        match args["filters"]["order"].as_str() {
            None | Some("") => {}
            Some("reverse") => comics.reverse(),
            _ => return Err("invalid_request"),
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    Ok(list_out(
        comics
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(project)
            .collect(),
        (comics.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn full(id: &str) -> Result<(String, Vec<Url>)> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let dom = Node::parse(&http(&work_url(id))?)?;
    let work = dom.require("[data-framer-name='作品詳情']")?;
    let title = work.require("h1")?.text()?;
    if title.is_empty() || work.require("[data-framer-name='標題'] p")?.text()? != "漫畫" {
        return Err("chapter_unavailable");
    }
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for img in work.all("[data-framer-name='內容'] img[alt^='阿布作品圖片'][src]")? {
        let url = picture(&img.attr("src")?)?;
        if url.host_str() != Some("imagedelivery.net") || !seen.insert(url.clone()) {
            return Err("parse_error");
        }
        pages.push(url);
    }
    if pages.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok((title, pages))
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (title, pages) = full(id)?;
    Ok(project(&Comic {
        id: id.into(),
        title,
        cover: pages[0].clone(),
    }))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (title, pages) = full(id)?;
    Ok(alloc::vec![C {
        id: format!("comic:{id}"),
        title,
        url: work_url(id),
        order: 0,
        count: Some(pages.len())
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("comic:").ok_or("invalid_request")?;
    let (_, urls) = full(id)?;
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
