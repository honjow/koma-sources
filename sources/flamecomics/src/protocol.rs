fn safe(v: &Value) -> bool {
    let s = format!("{} {} {}", v["type"], v["categories"], v["tags"]).to_lowercase();
    ![
        "novel",
        "hentai",
        "adult",
        "smut",
        "erotica",
        "pornographic",
        "mature",
        "ecchi",
    ]
    .iter()
    .any(|w| s.contains(w))
}
fn props(path: &str) -> Result<Value> {
    // The corresponding public SSR page carries the same Next.js pageProps as
    // upstream's build-id data route. No cached build ID or response headers.
    let raw = http(&format!("{BASE}{path}"), None)?;
    let start = raw.find("id=\"__NEXT_DATA__\"").ok_or("parse_error")?;
    let raw = &raw[start..];
    let start = raw.find('>').ok_or("parse_error")? + 1;
    let end = raw[start..].find("</script>").ok_or("parse_error")? + start;
    let data: Value = serde_json::from_str(&raw[start..end]).map_err(|_| "parse_error")?;
    data["props"]["pageProps"]
        .as_object()
        .map(|_| data["props"]["pageProps"].clone())
        .ok_or("parse_error")
}
fn number(s: &str) -> Result<u64> {
    s.parse().ok().filter(|n| *n > 0).ok_or("invalid_request")
}
fn image_url(mid: &str, token: Option<&str>, name: &str, stamp: &Value) -> Result<String> {
    number(mid)?;
    if name.contains('/') || name.contains('\\') {
        return Err("parse_error");
    };
    let mut u = Url::parse("https://cdn.flamecomics.xyz/uploads/images/series/")
        .map_err(|_| "parse_error")?;
    {
        let mut seg = u.path_segments_mut().map_err(|_| "parse_error")?;
        seg.pop_if_empty().push(mid);
        if let Some(t) = token {
            seg.push(t);
        }
        seg.push(name);
    }
    if let Some(ts) = stamp.as_i64() {
        u.set_query(Some(&ts.to_string()));
    }
    Ok(u.into())
}
fn as_item(v: &Value) -> Result<Value> {
    let id = text(&v["series_id"]);
    number(&id)?;
    let mut x = item(
        &id,
        v["title"].as_str().ok_or("parse_error")?,
        &image_url(
            &id,
            None,
            v["cover"].as_str().ok_or("parse_error")?,
            &v["last_edit"],
        )?,
    );
    x["url"] = json!(format!("{BASE}/series/{id}"));
    Ok(x)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let n = pg(v)?;
    let a = &v["args"];
    let latest = !search && a["listingId"].as_str() == Some("latest");
    let data = props(if latest { "/latest" } else { "/browse" })?;
    let mut rows: Vec<_> = data[if latest { "allSeries" } else { "series" }]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter(|x| x["series_id"].is_u64() && safe(x))
        .cloned()
        .collect();
    if search {
        let status = port_support::filter(
            a,
            "status",
            &[
                ("", ""),
                ("ongoing", ""),
                ("completed", ""),
                ("hiatus", ""),
                ("dropped", ""),
            ],
        )?;
        let genre = port_support::filter(
            a,
            "genre",
            &[
                ("", ""),
                ("Action", ""),
                ("Fantasy", ""),
                ("Adventure", ""),
                ("Comedy", ""),
                ("Romance", ""),
            ],
        )?;
        let norm = |s: &str| {
            s.to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || c.is_whitespace())
                .collect::<String>()
        };
        let q = norm(a["query"].as_str().unwrap_or(""));
        rows.retain(|x| {
            norm(x["title"].as_str().unwrap_or("")).contains(q.trim())
                && (status.is_empty()
                    || x["status"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(status)))
                && (genre.is_empty()
                    || x["categories"]
                        .as_array()
                        .is_some_and(|gs| gs.iter().any(|g| g.as_str() == Some(genre))))
        });
    }
    if !latest {
        rows.sort_by_key(|x| x["popularityRank"].as_u64().unwrap_or(u64::MAX));
    }
    let more = n * 20 < rows.len();
    Ok(list_out(
        rows.iter()
            .skip((n - 1) * 20)
            .take(20)
            .map(as_item)
            .collect::<Result<_>>()?,
        more.then_some(n + 1),
    ))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        alloc::vec![
            select(
                r,
                "status",
                "filter.status",
                &[
                    ("", "filter.any"),
                    ("ongoing", "filter.ongoing"),
                    ("completed", "filter.completed"),
                    ("hiatus", "filter.hiatus"),
                    ("dropped", "filter.cancelled")
                ],
                ""
            )?,
            select(
                r,
                "genre",
                "filter.genre",
                &[
                    ("", "filter.any"),
                    ("Action", "filter.action"),
                    ("Fantasy", "filter.fantasy"),
                    ("Adventure", "filter.adventure"),
                    ("Comedy", "filter.comedy"),
                    ("Romance", "filter.romance")
                ],
                ""
            )?
        ],
    )
}
fn work(mid: &str) -> Result<Value> {
    number(mid)?;
    let p = props(&format!("/series/{mid}"))?;
    if !safe(&p["series"]) {
        return Err("forbidden");
    };
    if text(&p["series"]["series_id"]) != mid {
        return Err("parse_error");
    };
    Ok(p)
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let p = work(args_id(v, "mangaId")?)?;
    let m = &p["series"];
    let mut x = as_item(m)?;
    x["description"] = json!(clean(m["description"].as_str().unwrap_or("")));
    x["authors"] = json!(m["author"]
        .as_array()
        .map(|a| a
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>())
        .unwrap_or_default());
    // Browse exposes categories, while the series detail uses tags (both
    // verified against the public SSR documents). Preserve the real type too.
    let mut tags = Vec::new();
    if let Some(t) = m["type"].as_str().filter(|s| !s.trim().is_empty()) {
        tags.push(t.trim().to_string());
    }
    for t in m["categories"]
        .as_array()
        .or_else(|| m["tags"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !t.trim().is_empty() && !tags.iter().any(|x| x == t.trim()) {
            tags.push(t.trim().to_string());
        }
    }
    x["tags"] = json!(tags);
    x["artists"] = m["artist"].clone();
    x["status"] = json!(
        match m["status"].as_str().unwrap_or("").to_lowercase().as_str() {
            "ongoing" => "ongoing",
            "completed" => "completed",
            "hiatus" => "hiatus",
            "dropped" => "cancelled",
            _ => "unknown",
        }
    );
    Ok(x)
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let p = work(mid)?;
    let a = p["chapters"].as_array().ok_or("parse_error")?;
    let mut out = Vec::new();
    for (i, c) in a.iter().enumerate() {
        if c["notice"].as_u64() == Some(1) {
            continue;
        };
        let token = c["token"].as_str().ok_or("parse_error")?;
        if token.is_empty()
            || !token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("parse_error");
        };
        let no = text(&c["chapter"]);
        let no = if no.contains('.') {
            no.trim_end_matches('0').trim_end_matches('.')
        } else {
            &no
        };
        let mut title =
            label(r, "chapter.number")?.replace("{number}", if no.is_empty() { "0" } else { no });
        if let Some(t) = c["title"].as_str().filter(|s| !s.trim().is_empty()) {
            title.push_str(" — ");
            title.push_str(t.trim());
        }
        out.push(C {
            id: format!("{mid}/{token}"),
            title,
            url: format!("{BASE}/series/{mid}/{token}"),
            count: None,
            order: a.len() - i - 1,
        });
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let mid = args_id(v, "mangaId")?;
    work(mid)?;
    let (owner, token) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    if owner != mid
        || token.is_empty()
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("invalid_request");
    };
    let p = props(&format!("/series/{mid}/{token}"))?;
    let c = &p["chapter"];
    if text(&c["series_id"]) != mid {
        return Err("parse_error");
    };
    if c["hidden"].as_i64().is_some_and(|n| n != 0) || c["draft"].as_i64().is_some_and(|n| n != 0) {
        return Err("chapter_locked");
    };
    let mut images = c["images"]
        .as_object()
        .ok_or("parse_error")?
        .iter()
        .map(|(k, v)| Ok((k.parse::<usize>().map_err(|_| "parse_error")?, v)))
        .collect::<Result<Vec<_>>>()?;
    images.sort_by_key(|(n, _)| *n);
    images
        .iter()
        .enumerate()
        .map(|(i, (n, m))| {
            if i != *n {
                return Err("parse_error");
            };
            image_url(
                mid,
                Some(token),
                m["name"].as_str().ok_or("parse_error")?,
                &c["release_date"],
            )
        })
        .collect()
}
fn image_request(raw: &str) -> Result<String> {
    let u = Url::parse(raw).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.host_str() != Some("cdn.flamecomics.xyz")
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !u.path().starts_with("/uploads/images/series/")
        || ![".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|e| u.path().to_lowercase().ends_with(e))
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
