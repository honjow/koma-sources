fn allowed_image_host(h: &str) -> bool {
    h == "badmachinery.com"
}
fn slug(s: &str) -> Result<&str> {
    if valid_slug(s) && !s.contains("..") {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn comic_url(s: &str) -> Result<Url> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.host_str() != Some("badmachinery.com")
        || u.username() != ""
        || u.password().is_some()
    {
        return Err("invalid_request");
    }
    let key = u
        .path()
        .strip_prefix("/comic/")
        .map(|s| s.trim_end_matches('/'))
        .ok_or("invalid_request")?;
    slug(key)?;
    Ok(u)
}
fn key_of(s: &str) -> Result<String> {
    let u = comic_url(s)?;
    Ok(u.path()
        .trim_matches('/')
        .strip_prefix("comic/")
        .ok_or("invalid_request")?
        .to_string())
}
fn origin_image(s: &str) -> Result<String> {
    let mut u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !["badmachinery.com", "i0.wp.com", "i1.wp.com", "i2.wp.com"]
            .contains(&u.host_str().unwrap_or(""))
    {
        return Err("invalid_request");
    }
    if u.host_str() != Some("badmachinery.com") {
        let p = u
            .path()
            .strip_prefix("/badmachinery.com/")
            .ok_or("invalid_request")?
            .to_string();
        u.set_host(Some("badmachinery.com"))
            .map_err(|_| "invalid_request")?;
        u.set_path(&format!("/{p}"));
        u.set_query(None);
    }
    if !u.path().starts_with("/wp-content/uploads/")
        || !matches!(
            u.path()
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "gif"
        )
    {
        return Err("invalid_request");
    }
    u.set_fragment(None);
    Ok(u.to_string())
}
struct Story {
    key: String,
    title: String,
    url: String,
}
fn stories() -> Result<Vec<Story>> {
    let d = document(&format!("{BASE}/"))?;
    let mut out: Vec<Story> = vec![];
    // Parent labels repeat their first child's URL. Keep the last (leaf) label;
    // never publish SOLVER/Circus Windows as duplicate works.
    for n in d.all("select#chapter option[value]")? {
        let Some(u) = n.attr("value").ok().filter(|s| comic_url(s).is_ok()) else {
            continue;
        };
        let key = key_of(&u)?;
        let title = n.text().unwrap_or_default().trim().to_string();
        if title.is_empty() {
            continue;
        }
        if let Some(x) = out.iter_mut().find(|x| x.key == key) {
            x.title = title;
        } else {
            out.push(Story { key, title, url: u });
        }
    }
    if out.is_empty() {
        return Err("parse_error");
    }
    Ok(out)
}
fn project(s: &Story) -> Value {
    let mut m = item(
        &format!("bm:{}", s.key),
        &s.title,
        &format!("{}#koma-cover", s.url),
    );
    m["authors"] = json!(["John Allison"]);
    m["url"] = json!(s.url);
    m["description"] = json!(DESCRIPTION);
    m["tags"] = json!(["Comedy", "Serial comic"]);
    m
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut v = json!({"filters":[{"id":"sort","type":"select","scope":"search","name":label(r,"filter.sort")?,"default":"site","options":[{"value":"site","label":label(r,"sort.site")?},{"value":"reverse","label":label(r,"sort.reverse")?},{"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true);
    }
    Ok(v)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search && v["args"]["listingId"].as_str().unwrap_or("catalog") != "catalog" {
        return Err("invalid_request");
    }
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    if !["site", "reverse", "title"].contains(&sort) {
        return Err("invalid_request");
    }
    let q = if search {
        v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    } else {
        String::new()
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let mut xs = stories()?
        .into_iter()
        .filter(|s| {
            q.is_empty()
                || format!("{} John Allison", s.title)
                    .to_lowercase()
                    .contains(&q)
        })
        .collect::<Vec<_>>();
    match sort {
        "reverse" => xs.reverse(),
        "title" => xs.sort_by_key(|s| s.title.to_lowercase()),
        _ => {}
    }
    let p = pg(v)?;
    let start = (p - 1).checked_mul(8).ok_or("invalid_request")?;
    let next = (start + 8 < xs.len()).then_some(p + 1);
    Ok(list_out(
        xs.iter().skip(start).take(8).map(project).collect(),
        next,
    ))
}
fn mid(v: &Value) -> Result<&str> {
    slug(
        args_id(v, "mangaId")?
            .strip_prefix("bm:")
            .ok_or("invalid_request")?,
    )
}
fn story(key: &str) -> Result<Story> {
    stories()?
        .into_iter()
        .find(|s| s.key == key)
        .ok_or("not_found")
}
fn taxonomy(d: &Node) -> Result<String> {
    let a = d
        .one("article.type-comic .comic-chapter a[href]")
        .ok_or("parse_error")?;
    let s = a.attr("href")?;
    let u = Url::parse(&s).map_err(|_| "parse_error")?;
    if u.scheme() != "https" || u.host_str() != Some("badmachinery.com") {
        return Err("parse_error");
    }
    let key = u
        .path()
        .trim_matches('/')
        .strip_prefix("chapter/")
        .ok_or("parse_error")?;
    slug(key)?;
    Ok(format!("{BASE}/chapter/{key}/"))
}
fn details(v: &Value) -> Result<Value> {
    let s = story(mid(v)?)?;
    let d = document(&s.url)?;
    let mut m = project(&s);
    let text = opt_text(&d, "article.comic-footnote .entry-content");
    if !text.is_empty() {
        m["description"] = json!(text);
    }
    let path = taxonomy(&d)?;
    let last = document(&format!("{path}?order=DESC&paged=1"))?;
    let last_title = opt_text(&last, "article.type-comic .entry-title");
    if last_title.to_ascii_lowercase().contains("concludes") {
        m["status"] = json!("completed");
    }
    // Other arcs are not labelled completed merely because they are archived.
    // A publisher may resume an arc; absent an explicit ending, unknown is honest.
    m["tags"] = json!(["Comedy", s.title]);
    Ok(m)
}
fn date_order(n: &Node) -> usize {
    let t = opt_text(n, ".entry-meta");
    let Some(date) = t.split(" on ").nth(1) else {
        return 0;
    };
    let p = date.split_whitespace().collect::<Vec<_>>();
    if p.len() < 3 {
        return 0;
    }
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let Some(month) = months.iter().position(|m| *m == p[0]) else {
        return 0;
    };
    let day = p[1].trim_end_matches(',').parse::<usize>().unwrap_or(0);
    let year = p[2].parse::<usize>().unwrap_or(0);
    if !(1..=31).contains(&day) || !(2000..=2100).contains(&year) {
        return 0;
    }
    year * 10000 + (month + 1) * 100 + day
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let key = mid(v)?;
    let d = document(&format!("{BASE}/comic/{key}/"))?;
    let path = taxonomy(&d)?;
    let order = match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => "ASC",
        "desc" => "DESC",
        _ => return Err("invalid_request"),
    };
    let page = pg(v)?;
    let d = document(&format!("{path}?order={order}&paged={page}"))?;
    let mut cs = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all("article.type-comic")? {
        let Some(a) = n.one(".entry-title a[href]") else {
            continue;
        };
        let Some(u) = a.attr("href").ok().filter(|s| comic_url(s).is_ok()) else {
            continue;
        };
        let slug = key_of(&u)?;
        if !seen.insert(slug.clone()) {
            continue;
        }
        let mut title = a.text().unwrap_or_else(|_| slug.clone());
        if title.trim().is_empty() {
            title = slug.clone();
        }
        cs.push(C {
            id: format!("bm-page:{key}:{slug}"),
            title,
            url: u,
            order: date_order(&n),
            locked: false,
        });
    }
    let next = if !cs.is_empty() && d.one("a.next.page-numbers").is_some() {
        Some(page + 1)
    } else {
        None
    };
    Ok((cs, next))
}
fn images(d: &Node) -> Result<Vec<String>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all("#comic img[src]")? {
        let Some(u) = n.attr("src").ok().and_then(|s| origin_image(&s).ok()) else {
            continue;
        };
        if seen.insert(u.clone()) {
            out.push(u);
        }
    }
    Ok(out)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let mut p = id
        .strip_prefix("bm-page:")
        .ok_or("invalid_request")?
        .split(':');
    let _work = slug(p.next().ok_or("invalid_request")?)?;
    let page = slug(p.next().ok_or("invalid_request")?)?;
    if p.next().is_some() {
        return Err("invalid_request");
    }
    let d = document(&format!("{BASE}/comic/{page}/"))?;
    Ok(images(&d)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, i, u))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let s = args_id(v, "url")?;
    let mut u = image_url(s)?;
    if u.fragment() == Some("koma-cover") {
        u.set_fragment(None);
        comic_url(u.as_str())?;
        let d = document(u.as_str())?;
        let url = images(&d)?
            .into_iter()
            .next()
            .ok_or("chapter_unavailable")?;
        return Ok(json!({"url":url,"headers":image_headers()}));
    }
    if u.fragment().is_some() {
        return Err("invalid_request");
    }
    Ok(json!({"url":origin_image(u.as_str())?,"headers":image_headers()}))
}
