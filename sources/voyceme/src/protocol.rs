const API: &str = "https://hasura.voyce.me/v1/graphql";
const CDN: &str = "https://dlkfxmdtxtzpb.cloudfront.net/";
const FIELDS:&str="id slug title thumbnail description status locked chapters_hide author {username nickname} genres {genre {id title}}";
const CHAPTER_FIELDS:&str="id title created_at publish_date displayed_exclusive locks(where:{_and:{is_active:{_eq:true},start_date:{_lte:\"now()\"},_or:[{end_date:{_is_null:true}},{end_date:{_gte:\"now()\"}}]}}){id rent_price buy_price}";
fn valid_slug(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 200
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("invalid_request");
    };
    Ok(s)
}
fn graph(query: &str, vars: Value) -> Result<Value> {
    let b = json!({"query":query,"variables":vars});
    let raw = port_support::request(
        API,
        "POST",
        json!({"Accept":"application/json","Content-Type":"application/json","Referer":format!("{BASE}/")}),
        Some(&b.to_string()),
    )?;
    let v: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
    if v["errors"].is_array() || !v["data"].is_object() {
        return Err("parse_error");
    };
    Ok(v["data"].clone())
}
fn base_where() -> Value {
    json!({"publish":{"_eq":1},"is_deleted":{"_eq":false},"type":{"id":{"_in":[2,4]}},"is_original":{"_eq":1},"locked":{"_eq":false}})
}
fn safe(v: &Value) -> bool {
    let gs = v["genres"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x["genre"]["title"].as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
        .to_lowercase();
    !v["chapters_hide"].as_bool().unwrap_or(false)
        && ![
            "adult", "smut", "hentai", "erotica", "porn", "nsfw", "sexual",
        ]
        .iter()
        .any(|s| gs.contains(s))
}
fn image_request(raw: &str) -> Result<String> {
    let s = if raw.starts_with("https://") {
        raw.to_string()
    } else {
        if raw.contains("..") || raw.starts_with('/') || raw.contains(':') {
            return Err("invalid_request");
        };
        format!("{CDN}{raw}")
    };
    let u = Url::parse(&s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !matches!(
            u.host_str(),
            Some("dlkfxmdtxtzpb.cloudfront.net" | "cdn.voyce.me")
        )
        || u.path().to_ascii_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
fn as_item(v: &Value) -> Result<Value> {
    let mid = valid_slug(v["slug"].as_str().ok_or("parse_error")?)?;
    let mut x = item(
        mid,
        v["title"].as_str().ok_or("parse_error")?,
        &image_request(v["thumbnail"].as_str().ok_or("parse_error")?)?,
    );
    x["status"] = json!(match v["status"].as_str() {
        Some("ongoing") => "ongoing",
        Some("completed") => "completed",
        Some("dropped") => "cancelled",
        _ => "unknown",
    });
    x["url"] = json!(format!("{BASE}/series/{mid}"));
    Ok(x)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let mut w = base_where();
    let mut order = "popular";
    if search {
        let q = a["query"].as_str().unwrap_or("").trim();
        if !q.is_empty() {
            w["title"] = json!({"_ilike":format!("%{}%",q.replace('%',"\\%").replace('_',"\\_"))})
        };
        let genre =
            port_support::filter(a, "genre", &[("", ""), ("4", ""), ("15", ""), ("6", "")])?;
        if !genre.is_empty() {
            w["genres"] =
                json!({"genre":{"id":{"_eq":genre.parse::<u64>().map_err(|_|"invalid_request")?}}})
        };
        let status =
            port_support::filter(a, "status", &[("", ""), ("ongoing", ""), ("completed", "")])?;
        if !status.is_empty() {
            w["status"] = json!({"_eq":status})
        };
        order = port_support::filter(a, "order", &[("", ""), ("popular", ""), ("latest", "")])?;
    } else if a["listingId"].as_str() == Some("latest") {
        order = "latest"
    }
    let order = if order == "latest" {
        json!([{"updated_at":"desc"},{"id":"asc"}])
    } else {
        json!([{"views_counts":{"count":"desc_nulls_last"}},{"id":"asc"}])
    };
    let query=format!("query($where:voyce_series_bool_exp!,$order:[voyce_series_order_by!]!,$offset:Int!,$limit:Int!){{voyce_series(where:$where,order_by:$order,offset:$offset,limit:$limit){{{FIELDS}}}}}");
    let d = graph(
        &query,
        json!({"where":w,"order":order,"offset":(p-1).checked_mul(10).ok_or("invalid_request")?,"limit":10}),
    )?;
    let rows = d["voyce_series"].as_array().ok_or("parse_error")?;
    let more = rows.len() == 10;
    Ok(list_out(
        rows.iter()
            .filter(|x| safe(x))
            .map(as_item)
            .collect::<Result<Vec<_>>>()?,
        more.then_some(p + 1),
    ))
}
fn work(mid: &str, chapters: bool) -> Result<Value> {
    valid_slug(mid)?;
    let mut w = base_where();
    w["slug"] = json!({"_eq":mid});
    let extra = if chapters {
        format!("chapters(where:{{publish:{{_eq:1}},is_deleted:{{_eq:false}}}},order_by:[{{created_at:asc}},{{id:asc}}]){{{CHAPTER_FIELDS}}}")
    } else {
        String::new()
    };
    let q=format!("query($where:voyce_series_bool_exp!){{voyce_series(where:$where,limit:1){{{FIELDS} {extra}}}}}");
    let d = graph(&q, json!({"where":w}))?;
    let m = d["voyce_series"]
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .ok_or("not_found")?;
    if !safe(&m) {
        return Err("forbidden");
    };
    Ok(m)
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let m = work(mid, false)?;
    let mut x = as_item(&m)?;
    x["description"] = json!(clean(&clean(m["description"].as_str().unwrap_or(""))));
    let author = m["author"]["nickname"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .or(m["author"]["username"].as_str());
    x["authors"] = json!(author.into_iter().collect::<Vec<_>>());
    x["tags"] = json!(m["genres"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|x| x["genre"]["title"].as_str())
        .collect::<Vec<_>>());
    Ok(x)
}
fn is_locked(v: &Value, i: usize) -> bool {
    i >= 8
        || v["displayed_exclusive"] == true
        || v["locks"].as_array().is_some_and(|a| !a.is_empty())
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let m = work(mid, true)?;
    let rows = m["chapters"].as_array().ok_or("parse_error")?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (i, e) in rows.iter().enumerate().rev() {
        let id = e["id"].as_u64().filter(|n| *n > 0).ok_or("parse_error")?;
        if !seen.insert(id) {
            continue;
        };
        let title = e["title"].as_str().unwrap_or("").trim();
        let title = if title.is_empty() {
            label(r, "chapter.untitled")?
        } else {
            title.to_string()
        };
        let title = if is_locked(e, i) {
            format!("{} {title}", label(r, "chapter.limited")?)
        } else {
            title
        };
        out.push(C {
            id: format!("{mid}/{id}"),
            title,
            url: format!("{BASE}/series/{mid}/{id}"),
            count: None,
            order: i,
        })
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let (mid, cid) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    valid_slug(mid)?;
    let id = cid
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or("invalid_request")?;
    if v["args"]["mangaId"].as_str().is_some_and(|s| s != mid) {
        return Err("invalid_request");
    };
    let m = work(mid, true)?;
    let (i, c) = m["chapters"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .enumerate()
        .find(|(_, c)| c["id"].as_u64() == Some(id))
        .ok_or("not_found")?;
    if is_locked(c, i) {
        return Err("chapter_locked");
    };
    let q="query($id:Int!){voyce_chapter_images(where:{chapter_id:{_eq:$id}},order_by:[{sort_order:asc},{id:asc}]){image}}";
    let d = graph(q, json!({"id":id}))?;
    d["voyce_chapter_images"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .map(|x| image_request(x["image"].as_str().ok_or("parse_error")?))
        .collect()
}
// The host offers these combinations with a keyword. Earlier empty-query requests
// are still handled in browse; the top-level listings use their own defaults.
fn filters(r: &[u8]) -> Result<Value> {
    let mut fs = Vec::new();
    for (id, key, opts) in [
        (
            "genre",
            "filter.genre",
            vec![
                ("", "filter.any"),
                ("4", "filter.action"),
                ("15", "filter.fantasy"),
                ("6", "filter.romance"),
            ],
        ),
        (
            "status",
            "filter.status",
            vec![
                ("", "filter.any"),
                ("ongoing", "filter.ongoing"),
                ("completed", "filter.completed"),
            ],
        ),
        (
            "order",
            "filter.order",
            vec![("popular", "filter.popular"), ("latest", "filter.latest")],
        ),
    ] {
        let mut options = Vec::new();
        for (value, k) in opts {
            options.push(json!({"value":value,"label":label(r,k)?}))
        }
        fs.push(json!({"id":id,"name":label(r,key)?,"type":"select","scope":"search","default":if id=="order"{"popular"}else{""},"options":options}))
    }
    Ok(json!({"useSearchForFilters":false,"filters":fs}))
}
