const API: &str = "https://official-website-api.webcomicsapp.com/api/web/v4/book";
fn id(s: &str) -> Result<&str> {
    if s.len() != 24 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid_request");
    };
    Ok(s)
}
fn api(path: &str, body: Value) -> Result<Value> {
    let raw = port_support::request(
        &format!("{API}/{path}"),
        "POST",
        json!({"Content-Type":"application/json","Accept":"application/json","lang":"0","Referer":format!("{BASE}/en/")}),
        Some(&body.to_string()),
    )?;
    let v: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
    match v["code"].as_i64() {
        Some(1000) => Ok(v["data"].clone()),
        Some(1208) => Err("chapter_locked"),
        _ => Err("unavailable"),
    }
}
fn genre_list(v: &Value) -> Vec<&str> {
    v["category"]
        .as_array()
        .or(v["sub_title"].as_array())
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}
fn safe(v: &Value) -> bool {
    let gs = genre_list(v).join(" ").to_lowercase();
    ![
        "adult", "smut", "hentai", "erotica", "porn", "nsfw", "novel",
    ]
    .iter()
    .any(|s| gs.contains(s))
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    let h = u.host_str().ok_or("invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !(h.ends_with(".mangaina.com") && h.len() > ".mangaina.com".len())
        || u.path().to_ascii_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_alphanumeric() || c == '_' {
            out.push(c)
        } else if !out.ends_with('-') {
            out.push('-')
        }
    }
    out.trim_matches('-').into()
}
fn as_item(v: &Value) -> Result<Value> {
    let mid = id(v["book_id"].as_str().ok_or("parse_error")?)?;
    let title = v["name"].as_str().ok_or("parse_error")?;
    let mut x = item(
        mid,
        title,
        &image_request(v["cover"].as_str().ok_or("parse_error")?)?,
    );
    let cats = genre_list(v);
    x["url"] = json!(format!(
        "{BASE}/en/{}/{}/{mid}",
        slug(cats.first().copied().unwrap_or("action")),
        slug(title)
    ));
    Ok(x)
}
fn unflatten(a: &[Value], index: i64, depth: usize, budget: &mut usize) -> Result<Value> {
    if index < 0 {
        return Ok(Value::Null);
    };
    if depth > 40 || *budget == 0 {
        return Err("parse_error");
    };
    *budget -= 1;
    let v = a.get(index as usize).ok_or("parse_error")?;
    match v {
        Value::Object(o) => {
            let mut out = serde_json::Map::new();
            for (k, v) in o {
                out.insert(
                    k.clone(),
                    unflatten(a, v.as_i64().ok_or("parse_error")?, depth + 1, budget)?,
                );
            }
            Ok(Value::Object(out))
        }
        Value::Array(vs) => {
            let mut out = Vec::new();
            for v in vs {
                out.push(unflatten(
                    a,
                    v.as_i64().ok_or("parse_error")?,
                    depth + 1,
                    budget,
                )?)
            }
            Ok(Value::Array(out))
        }
        _ => Ok(v.clone()),
    }
}
fn catalogue(genre: &str, status: &str, order: &str, p: usize) -> Result<Value> {
    let raw = http(
        &format!("{BASE}/en/genres/{genre}/{status}/{order}/{p}"),
        None,
    )?;
    // Only the public book-list node is expanded. Bounded depth/node count avoids
    // executing or recursively expanding unrelated Nuxt state/cyclic references.
    let start = raw.find("id=\"__NUXT_DATA__\"").ok_or("parse_error")?;
    let rest = &raw[start..];
    let a = rest.find('>').ok_or("parse_error")? + 1;
    let b = rest[a..].find("</script>").ok_or("parse_error")? + a;
    let root: Value = serde_json::from_str(&rest[a..b]).map_err(|_| "parse_error")?;
    let root = root.as_array().ok_or("parse_error")?;
    let i = root
        .iter()
        .position(|x| x.get("list").is_some() && x.get("pagination").is_some())
        .ok_or("parse_error")?;
    unflatten(root, i as i64, 0, &mut 10000)
}
fn work(mid: &str) -> Result<Value> {
    id(mid)?;
    let d = api("info", json!({"book_id":mid}))?;
    if !safe(&d)
        || !genre_list(&d)
            .iter()
            .any(|g| matches!(*g, "Action" | "Fantasy" | "Comedy" | "Sci-Fi"))
    {
        return Err("forbidden");
    };
    Ok(d)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let genre = if search {
        port_support::filter(
            a,
            "genre",
            &[
                ("action", ""),
                ("fantasy", ""),
                ("comedy", ""),
                ("sci-fi", ""),
            ],
        )?
    } else {
        "action"
    };
    let genre = if genre.is_empty() { "action" } else { genre };
    let status = if search {
        port_support::filter(
            a,
            "status",
            &[("", ""), ("all", ""), ("ongoing", ""), ("completed", "")],
        )?
    } else {
        "all"
    };
    let status = if status.is_empty() { "all" } else { status };
    let q = if search {
        a["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let d = if !q.is_empty() {
        api("search", json!({"word":q,"page":p,"size":20}))?
    } else {
        catalogue(
            genre,
            status,
            if !search && a["listingId"].as_str() == Some("latest") {
                "newest"
            } else {
                "hottest"
            },
            p,
        )?
    };
    let rows = d["list"].as_array().ok_or("parse_error")?;
    let more = d["pagination"]["next"].as_bool().ok_or("parse_error")?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        if !safe(row) {
            continue;
        };
        if !q.is_empty() {
            if !genre_list(row).iter().any(|g| slug(g) == genre) {
                continue;
            };
            if status != "all" {
                let w = work(row["book_id"].as_str().ok_or("parse_error")?)?;
                if w["status"].as_str().map(str::to_lowercase).as_deref() != Some(status) {
                    continue;
                }
            }
        };
        let x = as_item(row)?;
        if seen.insert(x["id"].clone().to_string()) {
            out.push(x)
        }
    }
    Ok(list_out(out, more.then_some(p + 1)))
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let d = work(mid)?;
    let mut x = as_item(&d)?;
    x["authors"] = json!(d["author"]
        .as_str()
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>());
    x["description"] = json!(clean(d["description"].as_str().unwrap_or("")));
    x["tags"] = json!(genre_list(&d));
    x["status"] = json!(match d["status"].as_str() {
        Some("Ongoing") => "ongoing",
        Some("Completed") => "completed",
        _ => "unknown",
    });
    Ok(x)
}
fn toc(mid: &str) -> Result<Value> {
    id(mid)?;
    api(
        "chapter/list",
        json!({"book_id":mid,"page":1,"size":9999,"sort":"desc"}),
    )
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let w = work(mid)?;
    let d = toc(mid)?;
    if d["pagination"]["next"] == true {
        return Err("result_too_large");
    };
    let rows = d["list"].as_array().ok_or("parse_error")?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let n = rows.len();
    for (i, e) in rows.iter().enumerate() {
        let cid = id(e["chapter_id"].as_str().ok_or("parse_error")?)?;
        if !seen.insert(cid.to_string()) {
            continue;
        };
        let title = e["name"].as_str().ok_or("parse_error")?;
        let title = if e["is_pay"] == true {
            format!("{} {title}", label(r, "chapter.locked")?)
        } else {
            title.to_string()
        };
        let index = e["index"].as_u64().ok_or("parse_error")?;
        out.push(C {
            id: format!("{mid}/{cid}"),
            title,
            url: format!(
                "{BASE}/en/{}/{}/{index}/{mid}",
                slug(genre_list(&w).first().copied().unwrap_or("Action")),
                slug(w["name"].as_str().ok_or("parse_error")?)
            ),
            count: None,
            order: n - i - 1,
        })
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let (mid, cid) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    id(mid)?;
    id(cid)?;
    if v["args"]["mangaId"].as_str().is_some_and(|s| s != mid) {
        return Err("invalid_request");
    };
    work(mid)?;
    let d = toc(mid)?;
    let e = d["list"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .find(|x| x["chapter_id"].as_str() == Some(cid))
        .ok_or("not_found")?;
    if e["is_pay"] == true {
        return Err("chapter_locked");
    };
    let d = api(
        "chapter/detail",
        json!({"book_id":mid,"chapter_id":cid,"index":e["index"]}),
    )?;
    let base = d["base_url"].as_str().ok_or("parse_error")?;
    d["images"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .map(|x| {
            image_request(&format!(
                "{base}{}",
                x["url"].as_str().ok_or("parse_error")?
            ))
        })
        .collect()
}
// The host offers these combinations with a keyword. Earlier empty-query requests
// are still handled in browse; the top-level listings use their own defaults.
fn filters(r: &[u8]) -> Result<Value> {
    let mut fs = Vec::new();
    for (id, key, options, default) in [
        (
            "genre",
            "filter.genre",
            vec![
                ("action", "filter.action"),
                ("fantasy", "filter.fantasy"),
                ("comedy", "filter.comedy"),
                ("sci-fi", "filter.scifi"),
            ],
            "action",
        ),
        (
            "status",
            "filter.status",
            vec![
                ("all", "filter.any"),
                ("ongoing", "filter.ongoing"),
                ("completed", "filter.completed"),
            ],
            "all",
        ),
    ] {
        let mut opts = Vec::new();
        for (value, k) in options {
            opts.push(json!({"value":value,"label":label(r,k)?}))
        }
        fs.push(json!({"id":id,"type":"select","name":label(r,key)?,"scope":"search","default":default,"options":opts}))
    }
    Ok(json!({"useSearchForFilters":false,"filters":fs}))
}
