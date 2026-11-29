fn allowed_image_host(h: &str) -> bool {
    h == "www.rice-boy.com" || h == "rice-boy.com"
}
fn book_key(s: &str) -> Result<&str> {
    if ["rb", "oot", "vattu", "3rdvoice"].contains(&s) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn title(key: &str) -> &'static str {
    match key {
        "rb" => "Rice Boy",
        "oot" => "Order of Tales",
        "vattu" => "Vattu",
        _ => "3rd Voice",
    }
}
fn synopsis(key: &str) -> &'static str {
    // Verified first-party book descriptions, not plots inferred from images.
    match key {
        "rb" => "A colorful, surreal fantasy adventure set in Overside. Evan Dahm's first long-format comic, serialized from April 2006 to May 2008.",
        "oot" => "The last member of a society of storytellers becomes involved in a plot dealing with secrets lost in the history of Overside. Completed in July 2010.",
        "vattu" => "An anthropological fantasy epic about empire and identity, following a girl from a nomadic culture amid a clash of cultures. Completed in September 2022.",
        _ => "An ongoing fantasy graphic novel about a world in apocalyptic crisis and the precarious lives of its inhabitants. Launched in late 2022.",
    }
}
fn books() -> Result<Vec<Value>> {
    let d = document(&format!("{BASE}/"))?;
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for a in d.all("a[href]")? {
        let Some(u) = a
            .attr("href")
            .ok()
            .and_then(|s| abs(BASE, &s).ok())
            .and_then(|s| Url::parse(&s).ok())
        else {
            continue;
        };
        if !allowed_image_host(u.host_str().unwrap_or("")) {
            continue;
        }
        let Ok(key) = book_key(u.path().trim_matches('/')) else {
            continue;
        };
        if !seen.insert(key.to_string()) {
            continue;
        }
        let image = a
            .one("img[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| abs(BASE, &s).ok())
            .unwrap_or_default();
        let mut m = item(&format!("riceboy:{key}"), title(key), &image);
        m["authors"] = json!(["Evan Dahm"]);
        m["description"] = json!(synopsis(key));
        m["status"] = json!(if key == "3rdvoice" {
            "ongoing"
        } else {
            "completed"
        });
        m["tags"] = json!(["Fantasy", "Graphic novel"]);
        m["url"] = json!(format!("{BASE}/{key}/"));
        out.push(m);
    }
    if out.is_empty() {
        return Err("parse_error");
    }
    Ok(out)
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":true,"supportsFilters":false},{"id":"ongoing","name":label(r,"listing.ongoing")?,"supportsPaging":true,"supportsFilters":false},{"id":"completed","name":label(r,"listing.completed")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut v = json!({"filters":[{"id":"status","type":"select","scope":"search","name":label(r,"filter.status")?,"default":"","options":[{"value":"","label":label(r,"filter.all")?},{"value":"ongoing","label":label(r,"status.ongoing")?},{"value":"completed","label":label(r,"status.completed")?}]},{"id":"sort","type":"select","scope":"search","name":label(r,"filter.sort")?,"default":"site","options":[{"value":"site","label":label(r,"sort.site")?},{"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true);
    }
    Ok(v)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let status = if search {
        v["args"]["filters"]["status"].as_str().unwrap_or("")
    } else {
        match v["args"]["listingId"].as_str().unwrap_or("catalog") {
            "catalog" => "",
            "ongoing" => "ongoing",
            "completed" => "completed",
            _ => return Err("invalid_request"),
        }
    };
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    if !["", "ongoing", "completed"].contains(&status) || !["site", "title"].contains(&sort) {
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
    let mut xs = books()?
        .into_iter()
        .filter(|m| {
            (status.is_empty() || m["status"].as_str() == Some(status))
                && (q.is_empty()
                    || format!("{} {} {}", m["title"], m["description"], m["authors"])
                        .to_lowercase()
                        .contains(&q))
        })
        .collect::<Vec<_>>();
    if sort == "title" {
        xs.sort_by_key(|m| m["title"].as_str().unwrap_or("").to_string());
    }
    let start = (p - 1).checked_mul(2).ok_or("invalid_request")?;
    let next = (start + 2 < xs.len()).then_some(p + 1);
    Ok(list_out(xs.into_iter().skip(start).take(2).collect(), next))
}
fn mid(v: &Value) -> Result<&str> {
    book_key(
        args_id(v, "mangaId")?
            .strip_prefix("riceboy:")
            .ok_or("invalid_request")?,
    )
}
fn details(v: &Value) -> Result<Value> {
    let key = mid(v)?;
    books()?
        .into_iter()
        .find(|m| m["id"].as_str() == Some(&format!("riceboy:{key}")))
        .ok_or("not_found")
}
fn page_num(s: &str) -> Result<&str> {
    if !s.is_empty()
        && s.len() <= 6
        && s.bytes().all(|c| c.is_ascii_digit())
        && s.parse::<u32>().unwrap_or(0) > 0
    {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let key = mid(v)?;
    let d = document(&format!("{BASE}/{key}/"))?;
    let mut cs = vec![];
    let mut seen = BTreeSet::new();
    // Preserve actual numbered index links. Art galleries and scene/comment links
    // may also have numeric labels; neither guessed ranges nor all digits suffice.
    for a in d.all("a[href]")? {
        let Some(u) = a
            .attr("href")
            .ok()
            .and_then(|s| abs(&format!("{BASE}/{key}/"), &s).ok())
            .and_then(|s| Url::parse(&s).ok())
        else {
            continue;
        };
        if !allowed_image_host(u.host_str().unwrap_or(""))
            || u.path() != format!("/{key}/index.php")
        {
            continue;
        }
        let Some(n) = u
            .query_pairs()
            .find(|(k, _)| k == "c")
            .map(|(_, x)| x.into_owned())
            .filter(|n| page_num(n).is_ok())
        else {
            continue;
        };
        if !seen.insert(n.clone()) {
            continue;
        }
        let text = a.text().unwrap_or_default();
        let page_title = if text.trim().is_empty() {
            n.as_str()
        } else {
            text.trim()
        };
        cs.push(C {
            id: format!("riceboy-page:{key}:{n}"),
            title: format!("{} — {}", title(key), page_title),
            url: u.to_string(),
            order: cs.len(),
            locked: false,
        });
    }
    if cs.is_empty() {
        return Err("parse_error");
    }
    let (cs, _) = finish_chapters(v, cs)?;
    let start = (pg(v)? - 1).checked_mul(200).ok_or("invalid_request")?;
    let next = (start + 200 < cs.len()).then_some(pg(v)? + 1);
    let rows = cs.into_iter().skip(start).take(200).collect::<Vec<_>>();
    Ok((rows, if start < seen.len() { next } else { None }))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let mut parts = id
        .strip_prefix("riceboy-page:")
        .ok_or("invalid_request")?
        .split(':');
    let key = book_key(parts.next().ok_or("invalid_request")?)?;
    let n = page_num(parts.next().ok_or("invalid_request")?)?;
    if parts.next().is_some() {
        return Err("invalid_request");
    }
    let u = format!("{BASE}/{key}/index.php?c={n}");
    let d = document(&u)?;
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for img in d.all("img[src]")? {
        let Some(s) = img
            .attr("src")
            .ok()
            .and_then(|s| abs(&u, &s).ok())
            .filter(|s| image_url(s).is_ok())
        else {
            continue;
        };
        let p = Url::parse(&s).map_err(|_| "parse_error")?;
        let Some(file) = p.path().strip_prefix(&format!("/{key}/")) else {
            continue;
        };
        if file.contains('/') || !supported(&p) || !seen.insert(s.clone()) {
            continue;
        }
        out.push(page_value(id, out.len(), &s));
    }
    Ok(out)
}
fn supported(u: &Url) -> bool {
    matches!(
        u.path()
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "webp"
    )
}
fn image_request(v: &Value) -> Result<Value> {
    let u = image_url(args_id(v, "url")?)?;
    if u.fragment().is_some()
        || !supported(&u)
        || !["/site/", "/rb/", "/oot/", "/vattu/", "/3rdvoice/"]
            .iter()
            .any(|p| u.path().starts_with(p))
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
