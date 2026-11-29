fn allowed_image_host(h: &str) -> bool {
    h == "www.docrat.com.au"
}
fn path_slug(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https" || u.host_str() != Some("www.docrat.com.au") {
        return Err("invalid_request");
    }
    let p = u
        .path()
        .strip_prefix("/comic/")
        .ok_or("invalid_request")?
        .trim_matches('/');
    if !valid_slug(p) {
        return Err("invalid_request");
    }
    Ok(p.into())
}
fn project(a: &Node) -> Result<Option<Value>> {
    let Some(h) = a.one("h2 a[href],h1") else {
        return Ok(None);
    };
    let title = h.text()?;
    if title.is_empty() {
        return Ok(None);
    }
    let u = h.attr("href").ok().or_else(|| {
        a.one(".post-details a[rel=bookmark]")
            .and_then(|n| n.attr("href").ok())
    });
    let Some(u) = u else { return Ok(None) };
    let slug = path_slug(&u)?;
    let img = a
        .one(".post-image img[src]")
        .and_then(|n| n.attr("src").ok())
        .unwrap_or_default();
    let fallback = format!("{u}#koma-cover");
    let mut m = item(
        &format!("dr:{slug}"),
        &title,
        if img.is_empty() { &fallback } else { &img },
    );
    m["authors"] = json!(["Jenner"]);
    m["url"] = json!(u);
    m["status"] = json!("completed");
    let note = opt_text(a, ".post-content");
    m["description"] = json!(if note.is_empty() {
        format!("{}\n\n{}", DESCRIPTION, title)
    } else {
        note
    });
    let mut tags = vec!["Doc Rat".to_string(), "Comic strip".into()];
    for x in a.all("a[rel=tag],a[href*='/collection/']")? {
        let s = x.text()?;
        if !s.is_empty() && !tags.contains(&s) {
            tags.push(s)
        }
    }
    m["tags"] = json!(tags);
    Ok(Some(m))
}
fn rows(d: &Node) -> Result<Vec<Value>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for a in d.all("article.webcomic1")? {
        if let Some(x) = project(&a)? {
            if seen.insert(x["id"].as_str().unwrap_or("").to_string()) {
                out.push(x)
            }
        }
    }
    Ok(out)
}
fn last_page(d: &Node) -> Result<usize> {
    let mut last = 1;
    for a in d.all("a.page-numbers[href]")? {
        if let Ok(u) = a
            .attr("href")
            .and_then(|s| Url::parse(&s).map_err(|_| "parse_error"))
        {
            if let Some(n) = u
                .path()
                .split("/page/")
                .nth(1)
                .and_then(|s| s.trim_matches('/').parse::<usize>().ok())
            {
                last = last.max(n)
            }
        }
    }
    Ok(last)
}
fn list_url(year: &str, q: &str, p: usize) -> Result<String> {
    let base = if year.is_empty() {
        if q.is_empty() {
            format!("{BASE}/archive/")
        } else {
            format!("{BASE}/")
        }
    } else {
        format!("{BASE}/collection/{year}/")
    };
    let base = if p > 1 {
        format!("{base}page/{p}/")
    } else {
        base
    };
    let mut u = Url::parse(&base).map_err(|_| "invalid_request")?;
    if !q.is_empty() {
        u.query_pairs_mut()
            .append_pair("s", q)
            .append_pair("post_type", "webcomic1");
    }
    Ok(u.to_string())
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"latest","name":label(r,"listing.latest")?,"kind":"latest","supportsPaging":true,"supportsFilters":false},{"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut v = json!({"filters":[{"id":"year","type":"select","scope":"search","name":label(r,"filter.year")?,"default":"","options":[{"value":"","label":label(r,"filter.all")?},{"value":"2006","label":"2006"},{"value":"2026","label":"2026"}]},{"id":"sort","type":"select","scope":"search","name":label(r,"filter.order")?,"default":"newest","options":[{"value":"newest","label":label(r,"sort.newest")?},{"value":"oldest","label":label(r,"sort.oldest")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true)
    }
    Ok(v)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let cursor = v["args"]["page"]["cursor"].as_str().unwrap_or("1");
    let (page_text, hint_text) = cursor.split_once('/').unwrap_or((cursor, ""));
    let p = page_text
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n < 20000)
        .ok_or("invalid_request")?;
    let hint = if hint_text.is_empty() {
        None
    } else {
        Some(
            hint_text
                .parse::<usize>()
                .ok()
                .filter(|n| *n > 0 && *n < 20000)
                .ok_or("invalid_request")?,
        )
    };
    let mut year = "";
    let mut q = "";
    let order = if search {
        year = v["args"]["filters"]["year"].as_str().unwrap_or("");
        q = v["args"]["query"].as_str().unwrap_or("").trim();
        if !["", "2006", "2026"].contains(&year) || q.len() > 256 {
            return Err("invalid_request");
        }
        v["args"]["filters"]["sort"].as_str().unwrap_or("newest")
    } else {
        match v["args"]["listingId"].as_str().unwrap_or("latest") {
            "latest" => "newest",
            "archive" => "oldest",
            _ => return Err("invalid_request"),
        }
    };
    if !["newest", "oldest"].contains(&order) {
        return Err("invalid_request");
    }
    // This theme ignores order=DESC. Reverse its real pagination, not dates or guessed URLs.
    // At most two archive documents per call, independent of the total archive size.
    // Carry the verified catalogue boundary in an opaque cursor. Later pages
    // need only their own document; refresh page 1 discovers newly added pages.
    let first = if p == 1 || hint.is_none() {
        Some(document(&list_url(year, q, 1)?)?)
    } else {
        None
    };
    let last = if let Some(d) = first.as_ref() {
        last_page(d)?
    } else {
        hint.ok_or("invalid_request")?
    };
    if p > last {
        return Ok(list_out(vec![], None));
    }
    let target = if order == "newest" { last + 1 - p } else { p };
    let mut xs = if target == 1 {
        if let Some(d) = first.as_ref() {
            rows(d)?
        } else {
            rows(&document(&list_url(year, q, 1)?)?)?
        }
    } else {
        rows(&document(&list_url(year, q, target)?)?)?
    };
    if order == "newest" {
        xs.reverse();
    }
    let next = if !xs.is_empty() && p < last {
        Some(format!("{}/{last}", p + 1))
    } else {
        None
    };
    Ok(json!({"items":xs,"page":{"hasMore":next.is_some(),"nextCursor":next}}))
}

fn work(v: &Value) -> Result<String> {
    let s = args_id(v, "mangaId")?
        .strip_prefix("dr:")
        .ok_or("invalid_request")?;
    if valid_slug(s) {
        Ok(s.into())
    } else {
        Err("invalid_request")
    }
}
fn details(v: &Value) -> Result<Value> {
    let s = work(v)?;
    let d = document(&format!("{BASE}/comic/{s}/"))?;
    let a = d.require("article.webcomic1")?;
    let mut m = project(&a)?.ok_or("not_found")?;
    if m["cover"]["url"]
        .as_str()
        .is_some_and(|u| u.ends_with("#koma-cover"))
    {
        let xs = image_urls(&d)?;
        m["cover"] = xs
            .first()
            .map(|u| cover(u))
            .unwrap_or_else(|| json!({"kind":"none"}));
    }
    Ok(m)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let s = work(v)?;
    let m = details(v)?;
    Ok((
        vec![C {
            id: format!("dr-page:{s}"),
            title: m["title"].as_str().unwrap_or(&s).into(),
            url: format!("{BASE}/comic/{s}/"),
            order: 0,
            locked: false,
        }],
        None,
    ))
}
fn image_urls(d: &Node) -> Result<Vec<String>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for i in d.all(".webcomic-image img[src]")? {
        let Some(u) = i
            .attr("src")
            .ok()
            .and_then(|s| image_url(&s).ok())
            .filter(|u| u.path().starts_with("/wp-content/uploads/"))
        else {
            continue;
        };
        if ["png", "jpg", "jpeg", "webp", "gif"]
            .contains(&u.path().rsplit('.').next().unwrap_or(""))
            && seen.insert(u.to_string())
        {
            out.push(u.to_string());
        }
    }
    Ok(out)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let s = id
        .strip_prefix("dr-page:")
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let d = document(&format!("{BASE}/comic/{s}/"))?;
    Ok(image_urls(&d)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, i, u))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if u.fragment() == Some("koma-cover") {
        path_slug(u.as_str())?;
        u.set_fragment(None);
        let d = document(u.as_str())?;
        let xs = image_urls(&d)?;
        return Ok(
            json!({"url":xs.first().ok_or("chapter_unavailable")?,"headers":image_headers()}),
        );
    }
    if u.fragment().is_some()
        || !u.path().starts_with("/wp-content/uploads/")
        || !["png", "jpg", "jpeg", "webp", "gif"]
            .contains(&u.path().rsplit('.').next().unwrap_or(""))
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
