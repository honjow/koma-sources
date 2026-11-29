fn slug(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 200
        || !s
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("invalid_request");
    };
    Ok(s)
}
fn xt(n: &Node, css: &str) -> String {
    n.one(css).and_then(|n| n.text().ok()).unwrap_or_default()
}
fn allow_tags(tags: &str) -> bool {
    let s = tags.to_lowercase();
    !["ecchi", "hentai", "erotica", "adult", "porn", "nsfw"]
        .iter()
        .any(|v| s.contains(v))
}
fn cover(n: &Node) -> Result<String> {
    let s = n
        .require(".item-thumb-wrapper img, .comic-info-left img")?
        .attr("src")?;
    image_request(&abs(&s)?)
}
const GENRES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("Action", "filter.action"),
    ("Comedy", "filter.comedy"),
    ("Romance", "filter.romance"),
    ("Fantasy", "filter.fantasy"),
    ("Slice of life", "filter.daily"),
];
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let q = if search {
        a["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let genre = if search {
        port_support::filter(a, "genre", GENRES)?
    } else {
        ""
    };
    if !genre.is_empty() {
        // The official genre index is complete and alphabetized. Filtering only
        // the current popular window would falsely show an empty genre.
        let doc = html(&format!("{BASE}/genres"))?;
        let mut rows = Vec::new();
        let mut seen = BTreeSet::new();
        for group in doc.all("div.pb-4")? {
            let header = xt(&group, "h5");
            if header.split('•').next().unwrap_or("").trim().to_lowercase() != genre.to_lowercase()
            {
                continue;
            };
            for n in group.all("a.text-decoration-none[href]")? {
                let h = n.attr("href")?;
                let Some(id) = h.strip_prefix("/comics/") else {
                    continue;
                };
                if id.contains('/') || !seen.insert(id.to_string()) {
                    continue;
                };
                slug(id)?;
                let title = n
                    .one(".item-thumb-wrapper img")
                    .and_then(|n| n.attr("alt").ok())
                    .unwrap_or_default();
                if title.is_empty()
                    || !allow_tags(&title)
                    || (!q.is_empty() && !title.to_lowercase().contains(&q.to_lowercase()))
                {
                    continue;
                };
                let Ok(c) = cover(&n) else { continue };
                let mut x = item(id, &title, &c);
                x["tags"] = json!([genre]);
                x["url"] = json!(format!("{BASE}/comics/{id}"));
                rows.push(x);
            }
        }
        let more = rows.len() > p * 16;
        return Ok(list_out(
            rows.into_iter().skip((p - 1) * 16).take(16).collect(),
            more.then_some(p + 1),
        ));
    }
    let mut u = Url::parse(&format!(
        "{BASE}/{}",
        if q.is_empty() { "comics" } else { "wksearch" }
    ))
    .map_err(|_| "invalid_request")?;
    u.query_pairs_mut()
        .append_pair("PageNumber", &p.to_string());
    if !q.is_empty() {
        u.query_pairs_mut().append_pair("Terms", q);
    } else if search || a["listingId"].as_str() != Some("latest") {
        u.query_pairs_mut().append_pair("SortBy", "page-views");
    }
    let doc = html(u.as_str())?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for n in doc.all("a.text-decoration-none[href]")? {
        let href = n.attr("href")?;
        let Some(id) = href.strip_prefix("/comics/") else {
            continue;
        };
        if id.contains('/') || !allow_tags(&xt(&n, ".webkom-card-subtitle")) {
            continue;
        };
        slug(id)?;
        let tags = xt(&n, ".webkom-card-subtitle");
        if !genre.is_empty() && !tags.split('•').any(|s| s.trim() == genre) {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        };
        let title = xt(&n, ".webkom-card-title");
        if title.is_empty() {
            continue;
        };
        let mut x = item(id, &title, &cover(&n)?);
        let names = tags
            .split('•')
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "Comic")
            .collect::<Vec<_>>();
        x["tags"] = json!(names);
        let author = xt(&n, ".webkom-card-subtitle2 span.p-1");
        x["authors"] = if author.is_empty() {
            json!([])
        } else {
            json!([author])
        };
        x["url"] = json!(format!("{BASE}/comics/{id}"));
        out.push(x)
    }
    let mut more = false;
    for n in doc.all(".pagination a[href]")? {
        let h = n.attr("href")?;
        if let Ok(u) = Url::parse(&abs(&h)?) {
            if u.query_pairs()
                .any(|(k, v)| k == "PageNumber" && v.parse::<usize>().is_ok_and(|n| n > p))
            {
                more = true;
            }
        }
    }
    Ok(list_out(out, more.then_some(p + 1)))
}
fn work(mid: &str) -> Result<Node> {
    slug(mid)?;
    let d = html(&format!("{BASE}/comics/{mid}"))?;
    if !allow_tags(&xt(&d, ".comic-genre")) {
        return Err("forbidden");
    };
    d.require("h3.comic-title")?;
    Ok(d)
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = slug(args_id(v, "mangaId")?)?;
    let d = work(mid)?;
    let mut x = item(mid, &xt(&d, "h3.comic-title"), &cover(&d)?);
    x["authors"] = json!(d
        .all(".comic-author a")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?);
    x["tags"] = json!(d
        .all(".comic-genre span")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?);
    x["description"] = json!(xt(&d, "#nav-profile"));
    x["url"] = json!(format!("{BASE}/comics/{mid}"));
    Ok(x)
}
fn chapters(v: &Value, _r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = slug(args_id(v, "mangaId")?)?;
    let d = work(mid)?;
    let nodes = d.all("#comic-list a.text-decoration-none[href]")?;
    let mut rows = Vec::new();
    let prefix = format!("/comics/{mid}/");
    let mut seen = BTreeSet::new();
    for n in nodes {
        let href = n.attr("href")?;
        let Some(id) = href.strip_prefix(&prefix) else {
            continue;
        };
        slug(id)?;
        if !seen.insert(id.to_string()) {
            continue;
        };
        rows.push((id.to_string(), xt(&n, ".webkom-card-title")))
    }
    let len = rows.len();
    let out = rows
        .into_iter()
        .enumerate()
        .map(|(i, (id, title))| C {
            id: format!("{mid}/{id}"),
            title,
            url: format!("{BASE}/comics/{mid}/{id}"),
            count: None,
            order: len - i - 1,
        })
        .collect();
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let (mid, cid) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    slug(mid)?;
    slug(cid)?;
    if v["args"]["mangaId"].as_str().is_some_and(|s| s != mid) {
        return Err("invalid_request");
    };
    work(mid)?;
    let d = html(&format!("{BASE}/comics/{mid}/{cid}"))?;
    if xt(&d, "title") == "WebKom" && d.text()?.contains("Login is Required") {
        return Err("chapter_locked");
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for n in d.all("img.wk-image")? {
        let u = image_request(&abs(&n.attr("src")?)?)?;
        if seen.insert(u.clone()) {
            out.push(u)
        }
    }
    if out.is_empty() && d.text()?.contains("Please login first") {
        return Err("chapter_locked");
    };
    Ok(out)
}
fn image_request(s: &str) -> Result<String> {
    let mut u = Url::parse(s).map_err(|_| "invalid_request")?;
    let p = u.path().to_lowercase();
    if u.scheme() != "https"
        || u.host_str() != Some("webkomph.com")
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !p.starts_with("/media/webkom")
        || ![".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|e| p.ends_with(e))
    {
        return Err("invalid_request");
    };
    u.set_query(None);
    Ok(u.into())
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(r, vec![select(r, "genre", "filter.genre", GENRES, "")?])
}
fn settings(_r: &[u8]) -> Result<Value> {
    Ok(json!({"settings":[]}))
}
