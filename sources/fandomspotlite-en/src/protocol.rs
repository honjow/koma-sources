const ARCHIVE: &str = "https://www.fandomspotlite.com/category/conventions/con-photo-galleries";
const DOMAIN: &str = "www.fandomspotlite.com";
const PAGE_SIZE: usize = 10;
const YEARS: &[&str] = &["2024", "2023", "2022", "2021", "2020", "2019"];

struct Album {
    id: String,
    title: String,
    cover: Option<Url>,
    author: String,
    description: String,
    year: String,
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, DOMAIN | "i0.wp.com")
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if is_picture(&u)
        && u.fragment().is_none()
        && (u.host_str() == Some(DOMAIN)
            || u.path()
                .starts_with("/www.fandomspotlite.com/wp-content/uploads/"))
    {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn article_id(url: &str) -> Option<String> {
    let u = port_support::absolute(BASE, url).ok()?;
    let id = u.path().trim_matches('/');
    (u.scheme() == "https"
        && u.host_str() == Some(DOMAIN)
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.query().is_none()
        && valid_slug(id))
    .then(|| id.to_string())
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 135
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn image(n: &Node) -> Option<Url> {
    ["data-src", "src"]
        .iter()
        .find_map(|k| n.attr(k).ok().and_then(|s| picture(&s).ok()))
}

fn year(article: &Node) -> String {
    article
        .one("time.published")
        .and_then(|x| x.attr("datetime").ok())
        .and_then(|s| {
            s.get(..4)
                .filter(|s| s.bytes().all(|x| x.is_ascii_digit()))
                .map(String::from)
        })
        .unwrap_or_default()
}

fn archive(n: usize) -> String {
    if n == 1 {
        ARCHIVE.into()
    } else {
        format!("{ARCHIVE}/page/{n}")
    }
}

fn directory(page: usize) -> Result<(Vec<Album>, bool)> {
    let raw = http(&archive(page))?;
    let dom = Node::parse(&raw)?;
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    for n in dom.all("article.status-publish.category-con-photo-galleries")? {
        let Some(a) = n.one(".entry-title a[href]") else {
            continue;
        };
        let title = a.text()?;
        let Some(id) = article_id(&a.attr("href")?) else {
            continue;
        };
        if !seen.insert(id.clone()) || title.is_empty() {
            continue;
        }
        items.push(Album {
            id,
            title,
            cover: n.one("img").and_then(|img| image(&img)),
            author: text(&n, ".author"),
            description: text(&n, ".entry-summary p"),
            year: year(&n),
        });
    }
    let next = dom
        .one("a.next.page-numbers")
        .and_then(|a| a.attr("href").ok())
        .is_some_and(|u| u.trim_end_matches('/') == archive(page + 1));
    if items.is_empty() {
        Err("parse_error")
    } else {
        Ok((items, next))
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.all")?;
    let mut options = alloc::vec![("", all.as_str())];
    options.extend(YEARS.iter().map(|y| (*y, *y)));
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "year",
            &label(r, "filter.year")?,
            "search",
            &options,
        )],
    ))
}

fn display(a: &Album) -> Value {
    let mut m = item(&a.id, &a.title, a.cover.as_ref().map_or("", Url::as_str));
    m["url"] = json!(format!("{BASE}/{}", a.id));
    m["description"] = json!(a.description);
    if !a.author.is_empty() {
        m["authors"] = json!([a.author]);
    }
    m["tags"] = json!(["Convention photography"]);
    m["status"] = json!("completed");
    m
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    if !search {
        let (albums, next) = directory(page)?;
        return Ok(list_out(
            albums.iter().map(display).collect(),
            next.then_some(page + 1),
        ));
    }
    let args = &v["args"];
    let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let selected = match args["filters"].get("year") {
        None => "",
        Some(x) => x
            .as_str()
            .filter(|y| y.is_empty() || YEARS.contains(y))
            .ok_or("invalid_request")?,
    };
    let start = (page - 1) * PAGE_SIZE;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    // Search the actual gallery category. WordPress general search also returns non-gallery widgets.
    let mut native = 1;
    loop {
        let (items, next) = directory(native)?;
        rows.extend(items.into_iter().filter(|a| {
            (selected.is_empty() || selected == a.year)
                && [a.title.as_str(), a.author.as_str()]
                    .iter()
                    .any(|t| t.to_lowercase().contains(&q))
                && seen.insert(a.id.clone())
        }));
        if rows.len() > start + PAGE_SIZE || !next {
            break;
        }
        native += 1;
    }
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(display)
            .collect(),
        next,
    ))
}

fn gallery_url(id: &str, page: usize) -> String {
    if page == 1 {
        format!("{BASE}/{id}")
    } else {
        format!("{BASE}/{id}/nggallery/page/{page}")
    }
}

fn gallery_dom(id: &str, page: usize) -> Result<Node> {
    if !valid_slug(id) || page == 0 || page > 1000 {
        return Err("invalid_request");
    }
    Node::parse(&http(&gallery_url(id, page))?)
}

fn gallery_images(body: &Node) -> Result<Vec<Url>> {
    let imgs = body.require(".ngg-galleryoverview")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for a in imgs.all("a.ngg-fancybox[href]")? {
        let u = picture(&a.attr("href")?)?;
        if seen.insert(u.clone()) {
            out.push(u);
        }
    }
    if out.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok(out)
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let dom = gallery_dom(id, 1)?;
    let a = dom.require("article.status-publish.category-con-photo-galleries")?;
    let title = a.require("h1.entry-title")?.text()?;
    let body = a.require(".entry-content")?;
    let imgs = gallery_images(&body)?;
    let cover = dom
        .one("meta[property='og:image']")
        .and_then(|x| x.attr("content").ok())
        .and_then(|s| picture(&s).ok())
        .or_else(|| imgs.first().cloned());
    Ok(display(&Album {
        id: id.into(),
        title,
        cover,
        author: text(&a, ".author"),
        description: text(&body, "p"),
        year: year(&a),
    }))
}

fn chapters(r: &[u8], v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let dom = gallery_dom(id, 1)?;
    let a = dom.require("article.status-publish.category-con-photo-galleries .entry-content")?;
    let first = gallery_images(&a)?.len();
    let prefix = format!("{BASE}/{id}/nggallery/page/");
    let mut last = 1;
    for link in a.all(".ngg-navigation a[href]")? {
        let href = link.attr("href")?;
        if let Some(n) = href
            .trim_end_matches('/')
            .strip_prefix(&prefix)
            .and_then(|s| s.parse::<usize>().ok())
        {
            if n <= 1000 {
                last = last.max(n);
            }
        }
    }
    let title = label(r, "chapter.album_page")?;
    Ok((1..=last)
        .map(|page| C {
            id: format!("gallery:{id}:{page}"),
            title: title.replace("{page}", &page.to_string()),
            url: gallery_url(id, page),
            order: page - 1,
            count: (page == 1).then_some(first),
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (id, p) = chapter
        .strip_prefix("gallery:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let page = p
        .parse::<usize>()
        .ok()
        .filter(|n| n.to_string() == p)
        .ok_or("invalid_request")?;
    let dom = gallery_dom(id, page)?;
    let a = dom.require("article.status-publish.category-con-photo-galleries .entry-content")?;
    let images = gallery_images(&a)?;
    Ok(images
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
