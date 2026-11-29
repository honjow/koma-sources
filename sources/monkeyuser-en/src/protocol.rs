// Specific provider entries whose published reader body is empty, or whose
// unexpanded template points to a verified 404. Do not drop optional covers.
const UNAVAILABLE: &[&str] = &[
    "2016/buildings-built-like-software",
    "2018/escape-the-office",
    "2019/_",
    "2021/fullstack-adventure",
    "2021/ready-for-qa",
    "2021/shy-developer",
    "2021/meeting",
    "2021/transition-to-2022",
    "2022/hammering-nails-animated",
    "2022/2022-year-in-review",
    "2023/todo",
];
fn allowed_image_host(h: &str) -> bool {
    h == "www.monkeyuser.com"
}
fn path_key(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https" || u.host_str() != Some("www.monkeyuser.com") {
        return Err("invalid_request");
    }
    let p = u.path().trim_matches('/');
    let (y, slug) = p.split_once('/').ok_or("invalid_request")?;
    if y.len() != 4
        || !y.bytes().all(|x| x.is_ascii_digit())
        || slug.is_empty()
        || slug.contains('/')
        || !slug
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || b"-_".contains(&x))
    {
        return Err("invalid_request");
    }
    Ok(p.into())
}
fn index() -> Result<Vec<Value>> {
    let j: Value =
        serde_json::from_str(&http(&format!("{BASE}/index.json"))?).map_err(|_| "parse_error")?;
    let mut xs = vec![];
    let mut seen = BTreeSet::new();
    for x in j.as_array().ok_or("parse_error")? {
        let Some(u) = x["url"].as_str().and_then(|s| abs(BASE, s).ok()) else {
            continue;
        };
        let Ok(key) = path_key(&u) else { continue };
        if UNAVAILABLE.contains(&key.as_str()) {
            continue;
        }
        if !seen.insert(key.clone()) {
            continue;
        }
        let title = x["title"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&key);
        let mut m = item(&format!("mu:{key}"), title, &format!("{u}#koma-cover"));
        m["url"] = json!(u);
        m["authors"] = json!(["MonkeyUser"]);
        m["description"] = json!(DESCRIPTION);
        m["status"] = json!("completed");
        m["tags"] = json!(["Programming", &key[..4]]);
        xs.push(m);
    }
    if xs.is_empty() {
        Err("parse_error")
    } else {
        Ok(xs)
    }
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"latest","name":label(r,"listing.latest")?,"kind":"latest","supportsPaging":true,"supportsFilters":false},{"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let xs = index()?;
    let mut years = BTreeSet::new();
    for x in xs {
        if let Some(y) = x["id"]
            .as_str()
            .and_then(|s| s.strip_prefix("mu:"))
            .and_then(|s| s.get(..4))
        {
            years.insert(y.to_string());
        }
    }
    let mut opts = vec![json!({"value":"","label":label(r,"filter.all")?})];
    for y in years.into_iter().rev() {
        opts.push(json!({"value":y,"label":y}));
    }
    let mut v = json!({"filters":[{"id":"year","type":"select","scope":"search","name":label(r,"filter.year")?,"default":"","options":opts},{"id":"sort","type":"select","scope":"search","name":label(r,"filter.order")?,"default":"newest","options":[{"value":"newest","label":label(r,"sort.newest")?},{"value":"oldest","label":label(r,"sort.oldest")?},{"value":"title","label":label(r,"sort.title")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true);
    }
    Ok(v)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let mut xs = index()?;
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
    let sort = if search {
        let y = v["args"]["filters"]["year"].as_str().unwrap_or("");
        if !y.is_empty() && (y.len() != 4 || !y.bytes().all(|x| x.is_ascii_digit())) {
            return Err("invalid_request");
        }
        xs.retain(|x| {
            (y.is_empty()
                || x["id"]
                    .as_str()
                    .unwrap_or("")
                    .starts_with(&format!("mu:{y}/")))
                && (q.is_empty()
                    || x["title"]
                        .as_str()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&q))
        });
        v["args"]["filters"]["sort"].as_str().unwrap_or("newest")
    } else {
        match v["args"]["listingId"].as_str().unwrap_or("latest") {
            "latest" => "newest",
            "archive" => "oldest",
            _ => return Err("invalid_request"),
        }
    };
    match sort {
        "newest" => {}
        "oldest" => xs.reverse(),
        "title" => xs.sort_by_key(|x| x["title"].as_str().unwrap_or("").to_lowercase()),
        _ => return Err("invalid_request"),
    };
    // The public home already publishes the newest real image URLs. Resolve
    // that one list document, not twenty reader pages, for the latest screen.
    if !search && p == 1 && v["args"]["listingId"].as_str().unwrap_or("latest") == "latest" {
        if let Ok(d) = document(BASE) {
            for n in d.all("img[src]")? {
                let Some(u) = n
                    .attr("src")
                    .ok()
                    .and_then(|s| abs(BASE, &s).ok())
                    .and_then(|s| image_url(&s).ok())
                else {
                    continue;
                };
                let mut parts = u.path().trim_matches('/').split('/');
                let y = parts.next().unwrap_or("");
                let slug = parts.next().unwrap_or("");
                if y.len() != 4
                    || !y.bytes().all(|x| x.is_ascii_digit())
                    || !["png", "jpg", "jpeg", "webp", "gif"]
                        .contains(&u.path().rsplit('.').next().unwrap_or(""))
                {
                    continue;
                }
                let id = format!("mu:{y}/{slug}");
                if let Some(m) = xs.iter_mut().find(|m| m["id"].as_str() == Some(&id)) {
                    m["cover"] = cover(u.as_str());
                }
            }
        }
    }
    let start = (p - 1) * 20;
    let next = (start + 20 < xs.len()).then_some(p + 1);
    Ok(list_out(
        xs.into_iter().skip(start).take(20).collect(),
        next,
    ))
}
fn work_key(v: &Value) -> Result<String> {
    let k = args_id(v, "mangaId")?
        .strip_prefix("mu:")
        .ok_or("invalid_request")?;
    let key = path_key(&format!("{BASE}/{k}/"))?;
    if UNAVAILABLE.contains(&key.as_str()) {
        return Err("not_found");
    }
    Ok(key)
}
fn images(d: &Node, key: &str) -> Result<Vec<(String, String)>> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all("img[src]")? {
        let Some(u) = n
            .attr("src")
            .ok()
            .and_then(|s| abs(BASE, &s).ok())
            .and_then(|s| image_url(&s).ok())
        else {
            continue;
        };
        if u.path().starts_with(&format!("/{key}/"))
            && ["png", "jpg", "jpeg", "webp", "gif"]
                .contains(&u.path().rsplit('.').next().unwrap_or(""))
            && seen.insert(u.to_string())
        {
            out.push((
                u.to_string(),
                n.attr("title")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| n.attr("alt").ok())
                    .unwrap_or_default(),
            ));
        }
    }
    // Some first-party pages publish malformed Markdown as literal text. Only
    // accept an explicit same-post image path, never synthesize a filename.
    let text = d.text()?;
    let prefix = format!("/{key}/");
    for (start, _) in text.match_indices(&prefix) {
        let raw = text[start..]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches([')', ']', '\"', '\'']);
        if !["png", "jpg", "jpeg", "webp", "gif"].contains(&raw.rsplit('.').next().unwrap_or("")) {
            continue;
        }
        let u = image_url(&format!("{BASE}{raw}"))?;
        if seen.insert(u.to_string()) {
            out.push((u.to_string(), String::new()));
        }
    }
    Ok(out)
}
fn details(v: &Value) -> Result<Value> {
    let key = work_key(v)?;
    let u = format!("{BASE}/{key}/");
    let d = document(&u)?;
    let raw = opt_text(&d, "title");
    let title = raw
        .split(" | ")
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(&key);
    let ims = images(&d, &key)?;
    let mut m = item(
        &format!("mu:{key}"),
        title,
        ims.first().map(|x| x.0.as_str()).unwrap_or(""),
    );
    m["authors"] = json!(["MonkeyUser"]);
    m["status"] = json!("completed");
    m["url"] = json!(u);
    let caption = ims
        .first()
        .map(|x| x.1.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(DESCRIPTION);
    m["description"] = json!(caption);
    let mut tags = vec!["Programming".to_string(), key[..4].to_string()];
    for a in d.all("a[href^='/tags/']")? {
        let text = a.text()?;
        if !text.is_empty() && !tags.contains(&text) {
            tags.push(text);
        }
    }
    m["tags"] = json!(tags);
    Ok(m)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let key = work_key(v)?;
    let m = details(v)?;
    Ok((
        vec![C {
            id: format!("mu-page:{key}"),
            title: m["title"].as_str().unwrap_or(&key).into(),
            url: format!("{BASE}/{key}/"),
            order: 0,
            locked: false,
        }],
        None,
    ))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let id = args_id(v, "chapterId")?;
    let key = id.strip_prefix("mu-page:").ok_or("invalid_request")?;
    path_key(&format!("{BASE}/{key}/"))?;
    if UNAVAILABLE.contains(&key) {
        return Err("chapter_unavailable");
    }
    let d = document(&format!("{BASE}/{key}/"))?;
    Ok(images(&d, key)?
        .iter()
        .enumerate()
        .map(|(i, x)| page_value(id, i, &x.0))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if u.fragment() == Some("koma-cover") {
        let key = path_key(u.as_str())?;
        if UNAVAILABLE.contains(&key.as_str()) {
            return Err("chapter_unavailable");
        }
        u.set_fragment(None);
        let d = document(u.as_str())?;
        let xs = images(&d, &key)?;
        let x = xs.first().ok_or("chapter_unavailable")?;
        return Ok(json!({"url":x.0,"headers":image_headers()}));
    }
    let p = u.path().trim_matches('/');
    let (year, rest) = p.split_once('/').ok_or("invalid_request")?;
    if year.len() != 4
        || !year.bytes().all(|x| x.is_ascii_digit())
        || !rest.contains('/')
        || u.fragment().is_some()
        || !["png", "jpg", "jpeg", "webp", "gif"]
            .contains(&u.path().rsplit('.').next().unwrap_or(""))
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
