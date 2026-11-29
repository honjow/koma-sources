// Only official /comics/ entries with public comic readers, not prose/Twi4.
const ORDER_KEY: &str = "chapterOrder_saizensen";
const WORKS: &[&str] = &[
    "karanokyoukai",
    "tsukinosango",
    "eregy-comics",
    "seishunrikon",
    "a-ya",
    "yoruaruku",
];
fn allowed_image_host(h: &str) -> bool {
    h == "sai-zen-sen.jp"
}
fn extra_settings(_: &[u8], _: &mut Vec<Value>) -> Result<()> {
    Ok(())
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut v = json!({"filters":[{"id":"sort","type":"select","name":label(r,"filter.sort")?,"scope":"search","default":"site","options":[{"value":"site","label":label(r,"sort.site")?},{"value":"title","label":label(r,"sort.title")?},{"value":"author","label":label(r,"sort.author")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true)
    };
    Ok(v)
}
fn catalogue() -> Result<Vec<Value>> {
    let d = document(&format!("{BASE}/comics/"))?;
    let mut xs = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all(".work-nav__item")? {
        let Some(a) = n.one(".work-nav__title a") else {
            continue;
        };
        let Some(href) = a.attr("href").ok() else {
            continue;
        };
        let Some(slug) = href
            .strip_prefix("/comics/")
            .and_then(|s| s.strip_suffix('/'))
            .filter(|s| WORKS.contains(s))
        else {
            continue;
        };
        if !seen.insert(slug.to_string()) {
            continue;
        };
        let title = a.text().unwrap_or_else(|_| slug.to_string());
        let thumb = n
            .one(".work-nav__image img")
            .and_then(|i| i.attr("src").ok())
            .and_then(|s| abs(BASE, &s).ok())
            .unwrap_or_default();
        let mut m = item(&format!("szs:{slug}"), &title, &thumb);
        m["url"] = json!(format!("{BASE}/comics/{slug}/"));
        m["authors"] = json!(n
            .all(".work-nav__author")?
            .into_iter()
            .filter_map(|a| a.text().ok())
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>());
        m["description"] = json!(opt_text(&n, ".work-nav__desc"));
        xs.push(m)
    }
    Ok(xs)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    if !search && v["args"]["listingId"].as_str().unwrap_or("catalog") != "catalog" {
        return Err("invalid_request");
    };
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    if !["site", "title", "author"].contains(&sort) {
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
    let mut xs = catalogue()?
        .into_iter()
        .filter(|m| {
            q.is_empty()
                || format!("{} {}", m["title"].as_str().unwrap_or(""), m["authors"])
                    .to_lowercase()
                    .contains(&q)
        })
        .collect::<Vec<_>>();
    if sort != "site" {
        xs.sort_by_key(|m| {
            if sort == "title" {
                m["title"].to_string()
            } else {
                m["authors"].to_string()
            }
        })
    };
    let next = (p * 3 < xs.len()).then_some(p + 1);
    Ok(list_out(
        xs.into_iter().skip((p - 1) * 3).take(3).collect(),
        next,
    ))
}
fn mid(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix("szs:")
        .filter(|s| WORKS.contains(s))
        .ok_or("invalid_request")
}
fn details(v: &Value) -> Result<Value> {
    let slug = mid(v)?;
    let mut m = catalogue()?
        .into_iter()
        .find(|x| x["id"] == format!("szs:{slug}"))
        .ok_or("not_found")?;
    let d = document(&format!("{BASE}/comics/{slug}/"))?;
    m["description"] = json!(opt_text(&d, "#synopsis .section-body"));
    let authors = d
        .all("#authors h3")?
        .into_iter()
        .filter_map(|n| n.text().ok())
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>();
    if !authors.is_empty() {
        m["authors"] = json!(authors)
    };
    Ok(m)
}
fn chapter_rows(slug: &str) -> Result<Vec<C>> {
    let d = document(&format!("{BASE}/comics/{slug}/"))?;
    let prefix = format!("/works/comics/{slug}/");
    let mut cs = vec![];
    let mut seen = BTreeSet::new();
    // Prefer the actual visible episode heading over a duplicate "read first"
    // navigation image. Keep unnamed public links as a numeric fallback.
    let mut links = d
        .all("a[href]")?
        .into_iter()
        .map(|a| {
            let title = a.text().unwrap_or_default();
            (a, title)
        })
        .collect::<Vec<_>>();
    links.sort_by_key(|(_, title)| title.trim().is_empty());
    for (a, text) in links {
        let Ok(h) = a.attr("href") else { continue };
        let Some(ch) = h
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix("/01.html"))
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        if !seen.insert(ch.to_string()) {
            continue;
        };
        cs.push(C {
            id: format!("szs-ch:{slug}/{ch}"),
            title: if text.trim().is_empty() {
                format!("{ch}")
            } else {
                text
            },
            url: format!("{BASE}{h}"),
            order: ch.parse().map_err(|_| "parse_error")?,
            locked: false,
        })
    }
    cs.sort_by_key(|c| c.order);
    for (i, c) in cs.iter_mut().enumerate() {
        c.order = i
    }
    Ok(cs)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    finish_chapters(v, chapter_rows(mid(v)?)?)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let (slug, ch) = id
        .strip_prefix("szs-ch:")
        .and_then(|s| s.split_once('/'))
        .filter(|(s, c)| {
            WORKS.contains(s) && !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit())
        })
        .ok_or("invalid_request")?;
    let rows = chapter_rows(slug)?;
    let c = rows
        .into_iter()
        .find(|c| c.id == id)
        .ok_or("chapter_locked")?;
    // Reader HTML puts public page images inside noscript. Parse their literal
    // markup independently of the host HTML parser's scripting flag.
    let body = http(&c.url)?
        .replace("<noscript>", "<div>")
        .replace("</noscript>", "</div>");
    let d = Node::parse(&body)?;
    let prefix = format!("/works/comics/{slug}/{ch}/01.res/");
    let mut seen = BTreeSet::new();
    let mut xs = vec![];
    // Modern pages and legacy native vertical strips are retained in DOM order.
    // This is not a scrambled image; never infer or fetch unlinked page filenames.
    for n in d.all("img[src]")? {
        let Ok(s) = n.attr("src") else { continue };
        let u = Url::parse(&abs(BASE, &s)?).map_err(|_| "parse_error")?;
        if u.host_str() != Some("sai-zen-sen.jp")
            || !u.path().starts_with(&prefix)
            || !matches!(
                u.path().rsplit('.').next(),
                Some("png" | "jpg" | "jpeg" | "webp")
            )
            || !seen.insert(u.to_string())
        {
            continue;
        };
        xs.push(page_value(id, xs.len(), u.as_str()))
    }
    Ok(xs)
}
