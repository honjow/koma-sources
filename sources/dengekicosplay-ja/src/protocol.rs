const HOST: &str = "hobby.dengeki.com";
const INDEX: &str = "/cosplay/";
const CHUNK: usize = 12;

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site(raw: &str) -> Result<Url> {
    let url = port_support::absolute(BASE, raw)?;
    if url.scheme() == "https"
        && url.host_str() == Some(HOST)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
    {
        Ok(url)
    } else {
        Err("invalid_request")
    }
}

fn work_path(path: &str) -> Result<&str> {
    let path = path.strip_prefix('/').unwrap_or(path).trim_end_matches('/');
    let (category, id) = path.split_once('/').ok_or("invalid_request")?;
    if matches!(category, "event" | "news" | "reviews")
        && (1..=12).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
    {
        Ok(path)
    } else {
        Err("invalid_request")
    }
}

fn picture(raw: &str) -> Result<Url> {
    let url = site(raw)?;
    if !url.path().starts_with("/ss/hobby/") || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"latest","listing.latest")?,listing(r,"events","listing.events")?]}),
    )
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn item_row(url: &Url, title: &str, cover_url: Option<&Url>) -> Result<Value> {
    let path = work_path(url.path())?;
    let mut row = item(
        &format!("dh:{path}"),
        title,
        cover_url.map_or("", Url::as_str),
    );
    row["url"] = json!(url.as_str());
    row["status"] = json!("completed");
    if cover_url.is_none() {
        // The event index publishes links, not thumbnails. The host must resolve
        // the logical cover through get_image_request rather than fetch the HTML.
        row["cover"] = json!({"kind":"url","url":format!("{url}#koma-cover")});
    }
    Ok(row)
}

fn recent(doc: &Node) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(".post-item")? {
        let Some(a) = card.one(".summary h3 a[href], .summary h2 a[href]") else {
            continue;
        };
        let Ok(url) = a.attr("href").and_then(|s| site(&s)) else {
            continue;
        };
        let Ok(path) = work_path(url.path()) else {
            continue;
        };
        let title = a.text()?;
        // This site mixes product announcements into its Cosplay feed.
        if !path.starts_with("event/")
            || !title.contains("コスプレ")
            || !title.contains("写真")
            || !seen.insert(path.to_string())
        {
            continue;
        }
        let cover = card
            .one(".thumb img")
            .and_then(|n| n.attr("data-lazy-src").ok().or_else(|| n.attr("src").ok()))
            .and_then(|s| picture(&s).ok());
        rows.push(item_row(&url, &title, cover.as_ref())?);
    }
    Ok(rows)
}

fn events(doc: &Node) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut chapter = String::new();
    let mut seen = BTreeSet::new();
    for n in doc.all("article .entry_body h4, article .entry_body a[href]")? {
        let title = n.text()?;
        if let Ok(link) = n.attr("href") {
            let Ok(u) = site(&link) else { continue };
            let Ok(path) = work_path(u.path()) else {
                continue;
            };
            if !path.starts_with("event/")
                || chapter.is_empty()
                || title.is_empty()
                || !seen.insert(path.to_string())
            {
                continue;
            }
            rows.push(item_row(&u, &format!("{chapter} · {title}"), None)?);
        } else if title.contains("写真レポート") {
            chapter = title;
        }
    }
    Ok(rows)
}

fn page_url(page: usize) -> String {
    if page == 1 {
        format!("{BASE}{INDEX}")
    } else {
        format!("{BASE}{INDEX}page/{page}")
    }
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let page = pg(v)?;
    let q = args["query"].as_str().unwrap_or("").trim();
    if q.len() > 256 {
        return Err("invalid_request");
    }
    if search && !q.is_empty() {
        if page > 1 {
            return Ok(list_out(Vec::new(), None));
        }
        // Native site search mixes product news into its results. Restrict search
        // to the curated index and recent Cosplay reports, with a fixed budget.
        let first = Node::parse(&http(&page_url(1))?)?;
        let mut rows = recent(&first)?;
        rows.extend(events(&first)?);
        for i in 2..=3 {
            rows.extend(recent(&Node::parse(&http(&page_url(i))?)?)?);
        }
        let q = q.to_lowercase();
        let mut seen = BTreeSet::new();
        rows.retain(|r| {
            r["title"]
                .as_str()
                .is_some_and(|t| t.to_lowercase().contains(&q))
                && r["id"]
                    .as_str()
                    .is_some_and(|id| seen.insert(id.to_string()))
        });
        return Ok(list_out(rows, None));
    }
    let listing = if search {
        "latest"
    } else {
        args["listingId"].as_str().unwrap_or("latest")
    };
    match listing {
        "events" => {
            let doc = Node::parse(&http(&page_url(1))?)?;
            let rows = events(&doc)?;
            let start = (page - 1) * CHUNK;
            let next = (start + CHUNK < rows.len()).then_some(page + 1);
            Ok(list_out(
                rows.into_iter().skip(start).take(CHUNK).collect(),
                next,
            ))
        }
        "latest" => {
            let doc = match http(&page_url(page)) {
                Err("not_found") if page > 1 => return Ok(list_out(Vec::new(), None)),
                x => Node::parse(&x?)?,
            };
            let want = format!("{INDEX}page/{}", page + 1);
            let next = doc.all(".wp-pagenavi a[href]")?.iter().any(|n| {
                n.attr("href")
                    .ok()
                    .and_then(|s| site(&s).ok())
                    .is_some_and(|u| u.path().trim_end_matches('/') == want)
            });
            Ok(list_out(recent(&doc)?, next.then_some(page + 1)))
        }
        _ => Err("invalid_request"),
    }
}

fn home(r: &[u8]) -> Result<Value> {
    let doc = Node::parse(&http(&page_url(1))?)?;
    let mut sections = Vec::new();
    for (id, mut rows) in [("events", events(&doc)?), ("latest", recent(&doc)?)] {
        rows.truncate(if id == "events" { 6 } else { 10 });
        if !rows.is_empty() {
            sections.push(json!({"id":id,"title":label(r,&format!("listing.{id}"))?,"kind":"mangaList","listingId":id,"items":rows}));
        }
    }
    Ok(json!({"sections":sections}))
}

struct Gallery {
    url: Url,
    title: String,
    description: String,
    cover: Option<Url>,
    pages: Vec<Url>,
}

fn gallery(raw: &str) -> Result<Gallery> {
    let path = work_path(raw)?;
    let url = site(&format!("/{path}/"))?;
    let doc = Node::parse(&http(url.as_str())?)?;
    let title = doc.require("article .titleBox h1")?.text()?;
    let mut seen = BTreeSet::new();
    let body = doc.require("article .entry_body")?;
    let pages = body
        .all("a.swipe.image[href]")?
        .iter()
        .filter_map(|n| n.attr("href").ok().and_then(|s| picture(&s).ok()))
        .filter(|u| seen.insert(u.as_str().to_string()))
        .collect::<Vec<_>>();
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    let cover = doc
        .one("meta[property='og:image']")
        .and_then(|n| n.attr("content").ok())
        .and_then(|s| picture(&s).ok());
    let description = doc
        .one("meta[property='og:description']")
        .and_then(|n| n.attr("content").ok())
        .unwrap_or_default();
    Ok(Gallery {
        url,
        title,
        description,
        cover,
        pages,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let g = gallery(id.strip_prefix("dh:").ok_or("invalid_request")?)?;
    let mut row = item_row(
        &g.url,
        &g.title,
        g.cover.as_ref().or_else(|| g.pages.first()),
    )?;
    row["description"] = json!(g.description);
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?
        .strip_prefix("dh:")
        .ok_or("invalid_request")?;
    let g = gallery(id)?;
    Ok(alloc::vec![C {
        id: format!("dhg:{id}"),
        title: g.title,
        url: g.url.into(),
        order: 0,
        count: Some(g.pages.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let g = gallery(id.strip_prefix("dhg:").ok_or("invalid_request")?)?;
    Ok(g.pages
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let u = if let Some(s) = raw.strip_suffix("#koma-cover") {
        let url = site(s)?;
        if url.query().is_some() || url.fragment().is_some() {
            return Err("invalid_request");
        }
        let g = gallery(url.path())?;
        g.cover
            .or_else(|| g.pages.into_iter().next())
            .ok_or("not_found")?
    } else {
        picture(raw)?
    };
    Ok(json!({"url":u.as_str(),"method":"GET","headers":image_headers()}))
}
