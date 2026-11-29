const API: &str = "https://www.buttersafe.com/wp-json/wp/v2";
const DEFAULT_AUTHOR: &str = "";
const IS_BUTTERSAFE: bool = true;
fn allowed_image_host(h: &str) -> bool {
    matches!(h, "www.buttersafe.com" | "buttersafe.wpenginepowered.com")
}
fn numeric(s: &str) -> Result<&str> {
    if !s.is_empty()
        && s.len() <= 10
        && s.bytes().all(|x| x.is_ascii_digit())
        && s.parse::<u64>().unwrap_or(0) > 0
    {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn api(path: &str, pairs: &[(&str, String)]) -> Result<Value> {
    let mut u = Url::parse(&format!("{API}{path}")).map_err(|_| "invalid_request")?;
    for (k, v) in pairs {
        u.query_pairs_mut().append_pair(k, v);
    }
    serde_json::from_str(&http(u.as_str())?).map_err(|_| "parse_error")
}
fn safe_post(v: &Value) -> bool {
    v["categories"].as_array().map_or(false, |a| {
        a.iter().any(|x| x.as_u64() == Some(3))
            && !a.iter().any(|x| [4].contains(&x.as_u64().unwrap_or(0)))
    })
}
fn post_id(s: &str) -> Result<Value> {
    let j = api(
        &format!("/posts/{}", numeric(s)?),
        &[
            (
                "_fields",
                "id,date,link,title,content,excerpt,categories,_embedded,_links".into(),
            ),
            ("_embed", "author,wp:term".into()),
        ],
    )?;
    if !safe_post(&j) {
        return Err("not_found");
    }
    Ok(j)
}
fn post(v: &Value) -> Result<Value> {
    post_id(
        args_id(v, "mangaId")?
            .strip_prefix("bs:")
            .ok_or("invalid_request")?,
    )
}
fn image_nodes(v: &Value) -> Vec<(String, String)> {
    let content = v["content"]["rendered"].as_str().unwrap_or("");
    let Ok(d) = Node::parse(
        &content
            .replace("<noscript>", "<div>")
            .replace("</noscript>", "</div>"),
    ) else {
        return vec![];
    };
    let Ok(nodes) = d.all("img[src]") else {
        return vec![];
    };
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in nodes {
        let Some(u) = n
            .attr("src")
            .ok()
            .and_then(|s| abs(BASE, &s).ok())
            .and_then(|s| image_url(&s).ok())
        else {
            continue;
        };
        if !u.path().starts_with("/wp-content/uploads/")
            || !matches!(
                u.path().rsplit('.').next(),
                Some("png" | "jpg" | "jpeg" | "webp")
            )
            || !seen.insert(u.to_string())
        {
            continue;
        }
        out.push((u.to_string(), n.attr("alt").unwrap_or_default()));
    }
    out
}
fn article_url(s: &str) -> Result<Url> {
    let u = image_url(s)?;
    let qp = u.query_pairs().collect::<Vec<_>>();
    if u.path() == "/"
        && u.host_str() == Some("www.buttersafe.com")
        && qp.len() == 1
        && qp[0].0 == "p"
        && numeric(&qp[0].1).is_ok()
    {
        return Ok(u);
    }
    let xs = u.path().trim_matches('/').split('/').collect::<Vec<_>>();
    if u.host_str() != Some("www.buttersafe.com")
        || xs.len() != 4
        || !xs[..3]
            .iter()
            .all(|s| s.bytes().all(|x| x.is_ascii_digit()))
        || !valid_slug(xs[3])
    {
        return Err("invalid_request");
    }
    Ok(u)
}
fn article_images(s: &str) -> Result<Vec<String>> {
    let u = article_url(s)?;
    let d = document(u.as_str())?;
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    // Only actual comic artwork, never the header logo, notices, or recommendations.
    for n in d.all("#comic img[src]")? {
        let Some(url) = n
            .attr("src")
            .ok()
            .and_then(|s| abs(u.as_str(), &s).ok())
            .filter(|s| image_url(s).is_ok())
        else {
            continue;
        };
        let p = Url::parse(&url).map_err(|_| "parse_error")?;
        if !p.path().starts_with("/comics/")
            || !matches!(
                p.path().rsplit('.').next(),
                Some("png" | "jpg" | "jpeg" | "webp")
            )
            || !seen.insert(url.clone())
        {
            continue;
        }
        out.push(url);
    }
    Ok(out)
}
fn project(v: &Value) -> Option<Value> {
    if !safe_post(v) {
        return None;
    }
    let n = v["id"].as_u64().filter(|n| *n > 0)?.to_string();
    let raw = plain(v["title"]["rendered"].as_str().unwrap_or(""));
    let title = if raw.trim().is_empty() {
        n.as_str()
    } else {
        raw.trim()
    };
    let imgs = image_nodes(v);
    let cover_url = if IS_BUTTERSAFE {
        v["link"]
            .as_str()
            .and_then(|s| article_url(s).ok())
            .map(|mut u| {
                u.set_fragment(Some("koma-cover"));
                u.to_string()
            })
            .unwrap_or_default()
    } else {
        imgs.first().map(|x| x.0.clone()).unwrap_or_default()
    };
    let mut m = item(&format!("bs:{n}"), title, &cover_url);
    m["url"] = json!(v["link"].as_str().unwrap_or(BASE));
    m["status"] = json!("completed");
    let mut authors = vec![];
    if let Some(xs) = v["_embedded"]["author"].as_array() {
        for x in xs {
            if let Some(s) = x["name"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
                authors.push(s.to_string())
            }
        }
    }
    if authors.is_empty() && !DEFAULT_AUTHOR.is_empty() {
        authors.push(DEFAULT_AUTHOR.into())
    }
    // Credit the creators by the names on the first-party About page,
    // rather than expose abbreviated WordPress login/display names.
    if !DEFAULT_AUTHOR.is_empty() {
        authors = vec![DEFAULT_AUTHOR.into()];
    } else {
        for a in &mut authors {
            *a = match a.to_lowercase().as_str() {
                "alex" => "Alex Culang".into(),
                "ray" | "raynato" => "Raynato Castro".into(),
                _ => a.clone(),
            };
        }
    }
    m["authors"] = json!(authors);
    let note = plain(v["content"]["rendered"].as_str().unwrap_or(""));
    let excerpt = plain(v["excerpt"]["rendered"].as_str().unwrap_or(""));
    // PDL strips normally have no prose synopsis. Keep the original caption/title,
    // rather than inventing a plot summary. Buttersafe's original notes are retained.
    m["description"] = json!(if !note.trim().is_empty() {
        note.trim()
    } else if !excerpt.trim().is_empty() {
        excerpt.trim()
    } else {
        title
    });
    let mut tags = BTreeSet::new();
    tags.insert(String::from("Comic"));
    if let Some(year) = v["date"]
        .as_str()
        .and_then(|s| s.get(..4))
        .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
    {
        tags.insert(year.to_string());
    }
    if let Some(groups) = v["_embedded"]["wp:term"].as_array() {
        for xs in groups.iter().filter_map(Value::as_array) {
            for x in xs {
                if x["taxonomy"] == "post_tag" {
                    if let Some(s) = x["name"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
                        tags.insert(plain(s));
                    }
                }
            }
        }
    }
    m["tags"] = json!(tags);
    Some(m)
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"latest","kind":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},{"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut bounds = vec![];
    for order in ["asc", "desc"] {
        let xs = api(
            "/posts",
            &[
                ("categories", "3".into()),
                ("categories_exclude", "4".into()),
                ("per_page", "1".into()),
                ("order", order.into()),
                ("_fields", "date".into()),
            ],
        )?;
        if let Some(y) = xs
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v["date"].as_str())
            .and_then(|s| s.get(..4))
            .and_then(|s| s.parse::<u32>().ok())
        {
            bounds.push(y);
        }
    }
    let mut opts = vec![json!({"value":"","label":label(r,"filter.all")?})];
    if bounds.len() == 2 && bounds[0] <= bounds[1] && bounds[1] - bounds[0] < 100 {
        for y in (bounds[0]..=bounds[1]).rev() {
            opts.push(json!({"value":y.to_string(),"label":y.to_string()}));
        }
    }
    let mut v = json!({"filters":[{"id":"year","type":"select","scope":"search","name":label(r,"filter.year")?,"default":"","options":opts},{"id":"sort","type":"select","scope":"search","name":label(r,"filter.sort")?,"default":"newest","options":[{"value":"newest","label":label(r,"sort.newest")?},{"value":"oldest","label":label(r,"sort.oldest")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true)
    }
    Ok(v)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let order = if search {
        match v["args"]["filters"]["sort"].as_str().unwrap_or("newest") {
            "newest" => "desc",
            "oldest" => "asc",
            _ => return Err("invalid_request"),
        }
    } else {
        match v["args"]["listingId"].as_str().unwrap_or("latest") {
            "latest" => "desc",
            "archive" => "asc",
            _ => return Err("invalid_request"),
        }
    };
    // One extra row proves there is another page; production envelopes have no headers.
    let mut pairs = vec![
        ("categories", "3".into()),
        ("categories_exclude", "4".into()),
        ("orderby", "date".into()),
        ("order", order.into()),
        ("per_page", "21".into()),
        ("offset", ((p - 1) * 20).to_string()),
        (
            "_fields",
            "id,date,link,title,content,excerpt,categories,_embedded,_links".into(),
        ),
        ("_embed", "author,wp:term".into()),
    ];
    if search {
        let q = v["args"]["query"].as_str().unwrap_or("").trim();
        if q.len() > 256 {
            return Err("invalid_request");
        }
        if !q.is_empty() {
            pairs.push(("search", q.into()));
        }
        let s = v["args"]["filters"]["year"].as_str().unwrap_or("");
        if !s.is_empty() {
            let year = s
                .parse::<u32>()
                .ok()
                .filter(|y| (1990..=2100).contains(y))
                .ok_or("invalid_request")?;
            pairs.push(("after", format!("{}-12-31T23:59:59", year - 1)));
            pairs.push(("before", format!("{}-01-01T00:00:00", year + 1)));
        }
    }
    let rows = api("/posts", &pairs)?;
    let rows = rows.as_array().ok_or("parse_error")?;
    let xs = rows.iter().take(20).filter_map(project).collect();
    Ok(list_out(xs, (rows.len() > 20).then_some(p + 1)))
}
fn details(v: &Value) -> Result<Value> {
    project(&post(v)?).ok_or("parse_error")
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let m = details(v)?;
    let n = args_id(v, "mangaId")?
        .strip_prefix("bs:")
        .ok_or("invalid_request")?;
    Ok((
        vec![C {
            id: format!("bs-ch:{n}"),
            title: m["title"].as_str().unwrap_or(n).into(),
            url: m["url"].as_str().unwrap_or(BASE).into(),
            order: 0,
            locked: false,
        }],
        None,
    ))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let n = args_id(v, "chapterId")?
        .strip_prefix("bs-ch:")
        .ok_or("invalid_request")?;
    let p = post_id(n)?;
    let urls = if IS_BUTTERSAFE {
        article_images(p["link"].as_str().unwrap_or(&format!("{BASE}/?p={n}")))?
    } else {
        image_nodes(&p).into_iter().map(|x| x.0).collect()
    };
    Ok(urls
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(args_id(v, "chapterId").unwrap_or(""), i, u))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if IS_BUTTERSAFE && u.fragment() == Some("koma-cover") {
        u.set_fragment(None);
        let urls = article_images(u.as_str())?;
        let url = urls.first().ok_or("chapter_unavailable")?;
        let mut url = image_url(url)?;
        url.set_host(Some("buttersafe.wpenginepowered.com"))
            .map_err(|_| "invalid_request")?;
        return Ok(json!({"url":url.as_str(),"headers":image_headers()}));
    }
    if u.fragment().is_some()
        || !matches!(
            u.path().rsplit('.').next(),
            Some("png" | "jpg" | "jpeg" | "webp")
        )
        || !u.path().starts_with(if IS_BUTTERSAFE {
            "/comics/"
        } else {
            "/wp-content/uploads/"
        })
    {
        return Err("invalid_request");
    }
    // Verified first-party CDN serves the same public comic asset path.
    // Its en0 transfer is stable; the website origin had a partial download.
    u.set_host(Some("buttersafe.wpenginepowered.com"))
        .map_err(|_| "invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
