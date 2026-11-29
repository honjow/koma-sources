// This English edition is intentionally limited to the site's main manga and
// HD color edition. Text fanfiction and unverified side-comic renderers are not
// silently treated as readable manga or imported through arbitrary URLs.
const ORDER_KEY: &str = "chapterOrder_dbmultiverse_en";
fn allowed_image_host(h: &str) -> bool {
    h == "www.dragonball-multiverse.com"
}
fn supported(book: &str) -> bool {
    matches!(book, "page" | "dbm-colors")
}
fn extra_settings(_: &[u8], _: &mut Vec<Value>) -> Result<()> {
    Ok(())
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut out = json!({"filters":[{"id":"version","type":"select","name":label(r,"filter.version")?,"scope":"search","default":"all","options":[{"value":"all","label":label(r,"version.all")?},{"value":"page","label":label(r,"version.main")?},{"value":"dbm-colors","label":label(r,"version.color")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        out["useSearchForFilters"] = json!(true)
    };
    Ok(out)
}
fn books() -> Result<Vec<Value>> {
    let doc = document(&format!("{BASE}/en/read.html"))?;
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in doc.all("#dbm-reads .dbm-read")? {
        let Some(a) = n.one("a.illustration") else {
            continue;
        };
        let Some(href) = a.attr("href").ok() else {
            continue;
        };
        let u = Url::parse(&abs(&format!("{BASE}/en/"), &href)?).map_err(|_| "parse_error")?;
        if u.host_str() != Some("www.dragonball-multiverse.com") || u.path() != "/en/chapters.html"
        {
            continue;
        };
        let Some(book) = u
            .query_pairs()
            .find(|(k, _)| k == "comic")
            .map(|(_, v)| v.into_owned())
            .filter(|s| supported(s))
        else {
            continue;
        };
        if !seen.insert(book.clone()) {
            continue;
        };
        let title = opt_text(&n, "h3");
        let thumb = n
            .one("a.illustration img")
            .and_then(|x| x.attr("src").ok())
            .and_then(|s| abs(BASE, &s).ok())
            .unwrap_or_default();
        let mut m = item(
            &format!("dbm:en:{book}"),
            if title.is_empty() { &book } else { &title },
            &thumb,
        );
        m["description"] = json!(opt_text(&n, "div"));
        m["url"] = json!(u.as_str());
        out.push(m)
    }
    Ok(out)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? > 1 {
        return Ok(list_out(vec![], None));
    };
    if !search && v["args"]["listingId"].as_str().unwrap_or("catalog") != "catalog" {
        return Err("invalid_request");
    };
    let version = if search {
        v["args"]["filters"]["version"].as_str().unwrap_or("all")
    } else {
        "all"
    };
    if version != "all" && !supported(version) {
        return Err("invalid_request");
    };
    let q = if search {
        v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    } else {
        String::new()
    };
    let xs = books()?
        .into_iter()
        .filter(|m| {
            (version == "all" || m["id"].as_str() == Some(&format!("dbm:en:{version}")))
                && (q.is_empty()
                    || format!(
                        "{} {}",
                        m["title"].as_str().unwrap_or(""),
                        m["description"].as_str().unwrap_or("")
                    )
                    .to_lowercase()
                    .contains(&q))
        })
        .collect();
    Ok(list_out(xs, None))
}
fn mid(v: &Value) -> Result<&str> {
    let s = args_id(v, "mangaId")?
        .strip_prefix("dbm:en:")
        .ok_or("invalid_request")?;
    if !supported(s) {
        return Err("permission_denied");
    };
    Ok(s)
}
fn details(v: &Value) -> Result<Value> {
    let book = mid(v)?;
    books()?
        .into_iter()
        .find(|x| x["id"].as_str() == Some(&format!("dbm:en:{book}")))
        .ok_or("not_found")
}
fn chapter_parts(s: &str) -> Result<(&str, &str)> {
    let (book, id) = s
        .strip_prefix("dbmch:en:")
        .and_then(|s| s.split_once("&chapter="))
        .ok_or("invalid_request")?;
    if !supported(book) {
        return Err("permission_denied");
    };
    if id.is_empty()
        || !id.bytes().all(|c| c.is_ascii_digit())
        || id
            .parse::<u32>()
            .ok()
            .filter(|i| *i > 0 && *i < 10000)
            .is_none()
    {
        return Err("invalid_request");
    };
    Ok((book, id))
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let book = mid(v)?;
    let d = document(&format!("{BASE}/en/chapters.html?comic={book}"))?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all(".cadrelect.chapter")? {
        let Some(a) = n.one("a[href]") else { continue };
        let u = Url::parse(&abs(&format!("{BASE}/en/"), &a.attr("href")?)?)
            .map_err(|_| "parse_error")?;
        if u.host_str() != Some("www.dragonball-multiverse.com") || u.path() != "/en/chapters.html"
        {
            continue;
        };
        let pairs = u.query_pairs().collect::<Vec<_>>();
        if !pairs.iter().any(|(k, v)| k == "comic" && v == book) {
            continue;
        };
        let Some(id) = pairs
            .iter()
            .find(|(k, _)| k == "chapter")
            .map(|(_, v)| v.to_string())
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        if !seen.insert(id.clone()) {
            continue;
        };
        let title = opt_text(&n, "h4");
        rows.push(C {
            id: format!("dbmch:en:{book}&chapter={id}"),
            title: if title.is_empty() {
                format!("#{id}")
            } else {
                title
            },
            url: u.to_string(),
            order: rows.len(),
            locked: false,
        })
    }
    rows.sort_by_key(|c| {
        c.id.rsplit('=')
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0)
    });
    for (i, c) in rows.iter_mut().enumerate() {
        c.order = i
    }
    finish_chapters(v, rows)
}
fn page_location(url: &Url, book: Option<&str>) -> bool {
    if url.host_str() != Some("www.dragonball-multiverse.com") || url.query().is_some() {
        return false;
    };
    let Some(p) = url
        .path()
        .strip_prefix("/en/")
        .and_then(|s| s.strip_suffix(".html"))
    else {
        return false;
    };
    let choices = if let Some(book) = book {
        vec![book]
    } else {
        vec!["page", "dbm-colors"]
    };
    choices.iter().any(|b| {
        p.strip_prefix(&format!("{b}-"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
    })
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let cid = args_id(v, "chapterId")?;
    let (book, chapter) = chapter_parts(cid)?;
    let url = format!("{BASE}/en/chapters.html?comic={book}&chapter={chapter}");
    let d = document(&url)?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    for a in d.all(".pageslist a[href]")? {
        let mut u = Url::parse(&abs(&format!("{BASE}/en/"), &a.attr("href")?)?)
            .map_err(|_| "parse_error")?;
        u.set_fragment(None);
        if !page_location(&u, Some(book)) {
            continue;
        };
        if !seen.insert(u.path().to_string()) {
            continue;
        };
        u.set_fragment(Some("koma-dbm-page"));
        pages.push(page_value(cid, pages.len(), u.as_str()))
    }
    Ok(pages)
}
fn resolve_image(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    let headers =
        json!({"Referer":format!("{BASE}/en/"),"Accept":"image/jpeg,image/png,image/webp"});
    if u.fragment() == Some("koma-dbm-page") {
        u.set_fragment(None);
        if !page_location(&u, None) {
            return Err("invalid_request");
        };
        let d = document(u.as_str())?;
        let n = d.one("#balloonsimg").ok_or("chapter_unavailable")?;
        // Supported English main/color pages use the site's server-rendered image.php
        // translation. Never silently drop a client-only translated speech balloon.
        if !n.all(".balloon")?.is_empty() {
            return Err("unsupported");
        };
        let raw = n
            .attr("src")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| n.one("img").and_then(|x| x.attr("src").ok()))
            .or_else(|| {
                let style = n.attr("style").ok()?;
                let value = style.split_once("url(")?.1.split_once(')')?.0;
                let value = value
                    .trim()
                    .trim_matches(char::from(34))
                    .trim_matches(char::from(39));
                (!value.is_empty()).then(|| value.to_string())
            })
            .ok_or("chapter_unavailable")?;
        let image = image_url(&abs(u.as_str(), &raw)?)?;
        // Dialogue-free spreads use the official neutral "ono" image as a
        // CSS background (e.g. pages 8–9). Preserve it; do not forge lg=en or
        // drop a spread. Client-translated balloons were rejected above.
        if image.path() != "/image.php"
            || !image
                .query_pairs()
                .any(|(k, v)| k == "lg" && matches!(v.as_ref(), "en" | "ono"))
        {
            return Err("unsupported");
        };
        return Ok(json!({"url":image.as_str(),"headers":headers}));
    }
    if u.fragment().is_some() || !(u.path().starts_with("/imgs/read/") || u.path() == "/image.php")
    {
        return Err("invalid_request");
    };
    Ok(json!({"url":u.as_str(),"headers":headers}))
}
