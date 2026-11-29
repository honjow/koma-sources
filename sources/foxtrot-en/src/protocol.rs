const ORDER_KEY: &str = "chapterOrder_foxtrot_unused";
const API: &str = "https://foxtrot.com/wp-json/wp/v2";
fn allowed_image_host(h: &str) -> bool {
    h == "foxtrot.com"
}
fn id(s: &str) -> Result<&str> {
    if !s.is_empty()
        && s.len() <= 10
        && s.bytes().all(|c| c.is_ascii_digit())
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
    v["categories"].as_array().map_or(false, |xs| {
        xs.iter().any(|x| x.as_u64() == Some(3))
            && !xs.iter().any(|x| matches!(x.as_u64(), Some(4 | 141)))
    })
}
fn post(v: &Value) -> Result<Value> {
    let pid = args_id(v, "mangaId")?
        .strip_prefix("foxpost:")
        .ok_or("invalid_request")?;
    post_id(id(pid)?)
}
fn post_id(pid: &str) -> Result<Value> {
    let j = api(
        &format!("/posts/{pid}"),
        &[(
            "_fields",
            "id,date,slug,link,title,content,categories".into(),
        )],
    )?;
    if !safe_post(&j) {
        return Err("permission_denied");
    };
    Ok(j)
}
fn content(v: &Value) -> &str {
    v["content"]["rendered"].as_str().unwrap_or("")
}
fn image_nodes(v: &Value) -> Vec<(String, String)> {
    let Ok(d) = Node::parse(content(v)) else {
        return vec![];
    };
    let Ok(ns) = d.all("img[src]") else {
        return vec![];
    };
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in ns {
        let Ok(s) = n.attr("src") else { continue };
        let Ok(u) = abs(BASE, &s).and_then(|s| image_url(&s)) else {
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
        };
        out.push((u.to_string(), n.attr("alt").unwrap_or_default()))
    }
    out
}
fn text(s: &str) -> String {
    Node::parse(s).and_then(|n| n.text()).unwrap_or_default()
}
fn cover_image(v: &Value, fallback: &str) -> String {
    // Actual publisher srcset previews keep lists light; reader URLs stay full-size.
    let Ok(doc) = Node::parse(content(v)) else {
        return fallback.into();
    };
    let Some(img) = doc.one("img[srcset]") else {
        return fallback.into();
    };
    let Ok(set) = img.attr("srcset") else {
        return fallback.into();
    };
    let mut choices = vec![];
    for candidate in set.split(',') {
        let parts = candidate.split_whitespace().collect::<Vec<_>>();
        if parts.len() != 2 {
            continue;
        }
        let Some(width) = parts[1]
            .strip_suffix('w')
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(url) = image_url(parts[0]) else {
            continue;
        };
        if (200..=512).contains(&width) && url.path().starts_with("/wp-content/uploads/") {
            choices.push((width, url.to_string()));
        }
    }
    choices.sort_by_key(|c| c.0);
    choices.pop().map_or_else(|| fallback.into(), |c| c.1)
}
fn project(v: &Value) -> Option<Value> {
    if !safe_post(v) {
        return None;
    };
    let n = v["id"].as_u64().filter(|n| *n > 0)?.to_string();
    let title = text(v["title"]["rendered"].as_str().unwrap_or(""));
    let date = v["date"].as_str().unwrap_or("").get(..10).unwrap_or("");
    let imgs = image_nodes(v);
    let mut m = item(
        &format!("foxpost:{n}"),
        if title.trim().is_empty() { &n } else { &title },
        &cover_image(v, imgs.first().map_or("", |x| x.0.as_str())),
    );
    m["authors"] = json!(["Bill Amend"]);
    m["status"] = json!("completed");
    let mut tags = vec![String::from("FoxTrot")];
    if let Some(year) = date.get(..4).filter(|s| !s.is_empty()) {
        tags.push(year.to_string());
    }
    m["tags"] = json!(tags);
    m["description"] = json!(imgs
        .first()
        .map_or_else(|| text(content(v)), |x| x.1.clone()));
    m["url"] = json!(v["link"].as_str().unwrap_or(BASE));
    Some(m)
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"latest","kind":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},{"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let cs = api("/categories", &[("per_page", "100".into())])?;
    let mut opts = vec![json!({"value":"","label":label(r,"filter.all")?})];
    let mut years = cs
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter(|c| c["count"].as_u64().unwrap_or(0) > 0)
        .filter_map(|c| c["name"].as_str())
        .filter(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
        .map(String::from)
        .collect::<Vec<_>>();
    years.sort();
    years.reverse();
    for y in years {
        opts.push(json!({"value":y,"label":y}))
    }
    let mut x = json!({"filters":[{"id":"year","type":"select","scope":"search","name":label(r,"filter.year")?,"default":"","options":opts},{"id":"sort","type":"select","scope":"search","name":label(r,"filter.sort")?,"default":"newest","options":[{"value":"newest","label":label(r,"sort.newest")?},{"value":"oldest","label":label(r,"sort.oldest")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        x["useSearchForFilters"] = json!(true)
    };
    Ok(x)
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
    let mut pairs = vec![
        ("categories", "3".into()),
        ("categories_exclude", "4,141".into()),
        ("orderby", "date".into()),
        ("order", order.into()),
        ("per_page", "21".into()),
        ("offset", ((p - 1) * 20).to_string()),
        (
            "_fields",
            "id,date,slug,link,title,content,categories".into(),
        ),
    ];
    if search {
        let q = v["args"]["query"].as_str().unwrap_or("").trim();
        if !q.is_empty() {
            pairs.push(("search", q.into()))
        };
        let year = v["args"]["filters"]["year"].as_str().unwrap_or("");
        if !year.is_empty() {
            let y = year
                .parse::<u32>()
                .ok()
                .filter(|n| (1988..=2100).contains(n))
                .ok_or("invalid_request")?;
            pairs.push(("after", format!("{y}-01-01T00:00:00")));
            pairs.push(("before", format!("{y}-12-31T23:59:59")))
        }
    }
    let j = api("/posts", &pairs)?;
    let rows = j.as_array().ok_or("parse_error")?;
    let next = (rows.len() > 20).then_some(p + 1);
    let xs = rows.iter().take(20).filter_map(project).collect();
    Ok(list_out(xs, next))
}
fn details(v: &Value) -> Result<Value> {
    project(&post(v)?).ok_or("parse_error")
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let j = post(v)?;
    let n = j["id"].as_u64().ok_or("parse_error")?;
    let m = project(&j).ok_or("parse_error")?;
    Ok((
        vec![C {
            id: format!("foxpost-ch:{n}"),
            title: m["title"].as_str().unwrap_or("").into(),
            url: j["link"].as_str().unwrap_or(BASE).into(),
            order: 0,
            locked: false,
        }],
        None,
    ))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let cid = args_id(v, "chapterId")?;
    let pid = id(cid.strip_prefix("foxpost-ch:").ok_or("invalid_request")?)?;
    let j = post_id(pid)?;
    Ok(image_nodes(&j)
        .into_iter()
        .enumerate()
        .map(|(i, (u, _))| page_value(cid, i, &u))
        .collect())
}
