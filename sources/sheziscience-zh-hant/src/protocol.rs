const ARCHIVE: &str = "https://shezi.org.tw/science/";
const ORGANIZATION: &str = "社子文教基金會";
const PAGE_SIZE: usize = 8;
const ORDER: &[(&str, &str)] = &[("", "filter.site"), ("reverse", "filter.reverse")];

struct Work {
    id: String,
    title: String,
    summary: String,
    cover: Option<Url>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "shezi.org.tw"
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if u.path().starts_with("/assets/images/panels/") && is_picture(&u) && u.fragment().is_none() {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn valid_slug(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn work_url(id: &str) -> Result<String> {
    if !valid_slug(id) {
        return Err("invalid_request");
    }
    Ok(format!("{ARCHIVE}{id}/"))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "archive", "listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let site = label(r, "filter.site")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "order",
            &label(r, "filter.order")?,
            "search",
            &[("", &site), ("reverse", &reverse)]
        )],
    ))
}

fn collection() -> Result<Vec<Work>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let grid = dom.require(".science-grid")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for card in grid.all("article.science-card")? {
        let Some(link) = card.one("a.science-card__link") else {
            continue;
        };
        let href = link.attr("href")?;
        let Some(id) = href
            .strip_prefix("/science/")
            .and_then(|s| s.strip_suffix('/'))
        else {
            continue;
        };
        let title = text(&card, "h2");
        if !valid_slug(id) || title.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        let cover = card
            .one("img")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s).ok());
        out.push(Work {
            id: id.to_string(),
            title,
            cover,
            summary: text(&card, ".science-card__body p:nth-of-type(2)"),
        });
    }
    if out.is_empty() {
        Err("parse_error")
    } else {
        Ok(out)
    }
}

fn display(work: &Work) -> Result<Value> {
    let mut m = item(
        &work.id,
        &work.title,
        work.cover.as_ref().map_or("", Url::as_str),
    );
    m["url"] = json!(work_url(&work.id)?);
    m["authors"] = json!([ORGANIZATION]);
    m["tags"] = json!(["自然小探險隊", "科學"]);
    m["status"] = json!("completed");
    m["description"] = json!(work.summary);
    Ok(m)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let mut rows = collection()?;
    if search {
        let q = v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        rows.retain(|w| {
            w.title.to_lowercase().contains(&q) || w.summary.to_lowercase().contains(&q)
        });
        if port_support::filter(&v["args"], "order", ORDER)? == "reverse" {
            rows.reverse();
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    let items = rows
        .iter()
        .skip(start)
        .take(PAGE_SIZE)
        .map(display)
        .collect::<Result<_>>()?;
    Ok(list_out(items, next))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    work_url(id)?;
    let works = collection()?;
    display(works.iter().find(|w| w.id == id).ok_or("not_found")?)
}

fn load_panels(id: &str) -> Result<(String, Vec<Url>)> {
    let url = work_url(id)?;
    let dom = Node::parse(&http(&url)?)?;
    let main = dom.require("main")?;
    let title = main.require("h1")?.text()?;
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for node in main.all("figure.panel-reader__item")? {
        // Monolingual readers omit lang. Bilingual readers explicitly label each figure.
        let lang = node.attr("lang").unwrap_or_default();
        if !lang.is_empty() && lang != LANG {
            continue;
        }
        if let Some(img) = node.one("a[href]") {
            let url = picture(&img.attr("href")?)?;
            if seen.insert(url.clone()) {
                pages.push(url);
            }
        }
    }
    if pages.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok((title, pages))
    }
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (title, pages) = load_panels(id)?;
    Ok(alloc::vec![C {
        id: format!("science:{id}"),
        title,
        url: work_url(id)?,
        order: 0,
        count: Some(pages.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("science:").ok_or("invalid_request")?;
    let (_, pages) = load_panels(id)?;
    Ok(pages
        .iter()
        .enumerate()
        .map(|(i, p)| page_value(chapter, &i.to_string(), i, p.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
