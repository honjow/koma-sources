mod dates;
const ORDER_KEY: &str = "chapterOrder_schlockmercenary";
fn allowed_image_host(h: &str) -> bool {
    h == "www.schlockmercenary.com"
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
    let mut x = json!({"filters":[{"id":"sort","type":"select","scope":"search","name":label(r,"filter.sort")?,"default":"site","options":[{"value":"site","label":label(r,"sort.site")?},{"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        x["useSearchForFilters"] = json!(true)
    };
    Ok(x)
}
struct Book {
    m: Value,
    start: String,
    end: String,
}
fn books() -> Result<Vec<Book>> {
    let d = document(&format!("{BASE}/archives/"))?;
    let nodes = d.all("div.archive-book")?;
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    for (i, n) in nodes.iter().enumerate() {
        let Some(a) = n.one("h4 a") else { continue };
        let title = a.text().unwrap_or_default();
        if !title.starts_with("Book ") {
            continue;
        };
        let Ok(href) = a.attr("href") else { continue };
        let Some(start) = href.strip_prefix('/').filter(|s| dates::parse(s).is_some()) else {
            continue;
        };
        let end = nodes
            .get(i + 1)
            .and_then(|n| n.one("h4 a"))
            .and_then(|a| a.attr("href").ok())
            .and_then(|s| s.strip_prefix('/').map(String::from))
            .filter(|s| dates::parse(s).is_some())
            .ok_or("parse_error")?;
        if !seen.insert(start.to_string()) {
            continue;
        };
        let thumb = n
            .one("img.book-cover")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| abs(BASE, &s).ok())
            .unwrap_or_default();
        let mut m = item(&format!("schlock:{start}"), &title, &thumb);
        m["authors"] = json!(["Howard Tayler"]);
        m["status"] = json!("completed");
        m["description"] = json!(opt_text(n, "p"));
        m["tags"] = json!(["Science fiction", "Comedy"]);
        m["url"] = json!(format!("{BASE}/{start}"));
        rows.push(Book {
            m,
            start: start.to_string(),
            end,
        });
    }
    Ok(rows)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    if !search && v["args"]["listingId"].as_str().unwrap_or("catalog") != "catalog" {
        return Err("invalid_request");
    };
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    if !["site", "title"].contains(&sort) {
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
    let mut xs = books()?
        .into_iter()
        .map(|b| b.m)
        .filter(|m| {
            q.is_empty()
                || format!("{} {}", m["title"], m["description"])
                    .to_lowercase()
                    .contains(&q)
        })
        .collect::<Vec<_>>();
    if sort == "title" {
        xs.sort_by_key(|m| m["title"].to_string())
    };
    let next = (page * 5 < xs.len()).then_some(page + 1);
    Ok(list_out(
        xs.into_iter().skip((page - 1) * 5).take(5).collect(),
        next,
    ))
}
fn mid(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix("schlock:")
        .filter(|s| dates::parse(s).is_some())
        .ok_or("invalid_request")
}
fn book(start: &str) -> Result<Book> {
    books()?
        .into_iter()
        .find(|b| b.start == start)
        .ok_or("not_found")
}
fn details(v: &Value) -> Result<Value> {
    Ok(book(mid(v)?)?.m)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let b = book(mid(v)?)?;
    // Each officially daily strip is a chapter. Reading one day may contain
    // multiple actual image elements; get_pages discovers all of them in one GET.
    // Never scan hundreds of day documents before entering the reader.
    let days = dates::range(&b.start, &b.end).ok_or("parse_error")?;
    let cs = days
        .into_iter()
        .enumerate()
        .map(|(i, date)| C {
            id: format!("schlockday:{}/{date}", b.start),
            title: date.clone(),
            url: format!("{BASE}/{date}"),
            order: i,
            locked: false,
        })
        .collect();
    finish_chapters(v, cs)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let (start, date) = id
        .strip_prefix("schlockday:")
        .and_then(|s| s.split_once('/'))
        .filter(|(a, b)| dates::parse(a).is_some() && dates::parse(b).is_some())
        .ok_or("invalid_request")?;
    let b = book(start)?;
    if date < b.start.as_str() || date >= b.end.as_str() {
        return Err("chapter_locked");
    };
    let d = document(&format!("{BASE}/{date}"))?;
    let selector = format!("div#strip-{date} > img");
    let mut xs = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all(&selector)? {
        let u = image_url(&abs(BASE, &n.attr("src")?)?)?;
        if u.path().starts_with("/strip/") && seen.insert(u.to_string()) {
            xs.push(page_value(id, xs.len(), u.as_str()))
        }
    }
    Ok(xs)
}
