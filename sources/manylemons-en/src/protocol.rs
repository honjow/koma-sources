const WORK: &str = "manylemons:work:";
const CHAPTER: &str = "manylemons:chapter:";
const CHUNK: usize = 32;
const EXCLUDED_ROOTS: &[u64] = &[1, 323, 399];

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "order",
            "filter.order",
            &[("", "filter.site"), ("recent", "filter.recent")],
        )?],
    ))
}

fn api(method: &str, params: &[(&str, &str)]) -> Result<Value> {
    let mut url = Url::parse(&format!("{BASE}/ws.php")).map_err(|_| "internal_error")?;
    url.query_pairs_mut()
        .append_pair("format", "json")
        .append_pair("method", method)
        .extend_pairs(params.iter().copied());
    let payload: Value = serde_json::from_str(&http(url.as_str())?).map_err(|_| "parse_error")?;
    if payload["stat"] != "ok" {
        return Err("not_found");
    }
    Ok(payload)
}

fn tree(params: &[(&str, &str)]) -> Result<Vec<Value>> {
    api("pwg.categories.getList", params)?["result"]["categories"]
        .as_array()
        .cloned()
        .ok_or("parse_error")
}

fn root_of(row: &Value) -> Option<u64> {
    let id = positive(row["uppercats"].as_str()?.split(',').next()?)?;
    (row["status"] == "public" && !EXCLUDED_ROOTS.contains(&id)).then_some(id)
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.manylemons.co.uk"
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    (u.fragment().is_none()
        && is_picture(&u)
        && (u.path().starts_with("/galleries/") || u.path().starts_with("/_data/i/galleries/")))
    .then_some(u)
}

fn cover_of(row: &Value) -> Option<Url> {
    picture(row["tn_url"].as_str()?)
}

fn album_url(row: &Value) -> String {
    // The numeric Piwigo category permalink remains usable if a label changes.
    format!(
        "{BASE}/index/category/{}",
        row["id"].as_u64().unwrap_or_default()
    )
}

fn card(row: &Value, id: u64) -> Option<Value> {
    let title = row["name_raw"]
        .as_str()
        .or_else(|| row["name"].as_str())?
        .trim();
    if title.is_empty() {
        return None;
    }
    let cover = cover_of(row);
    let mut out = item(
        &format!("{WORK}{id}"),
        title,
        cover.as_ref().map_or("", Url::as_str),
    );
    out["status"] = json!("completed");
    out["authors"] = json!(["ManyLemons"]);
    out["url"] = json!(album_url(row));
    Some(out)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search && !matches!(v["args"]["listingId"].as_str(), None | Some("archive")) {
        return Err("invalid_request");
    }
    let recent = search && filter_value(v, "order", &["recent"])? == "recent";
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let roots = tree(&[])?;
    let mut matches: Vec<_> = roots
        .iter()
        .filter_map(|row| {
            let id = row["id"].as_u64()?;
            if root_of(row) != Some(id) || row["total_nb_images"].as_u64().unwrap_or(0) == 0 {
                return None;
            }
            let result = card(row, id)?;
            result["title"]
                .as_str()?
                .to_lowercase()
                .contains(&q)
                .then_some((row["max_date_last"].as_str().unwrap_or(""), result))
        })
        .collect();
    if recent {
        matches.sort_by(|a, b| b.0.cmp(a.0));
    }
    browse_page(v, matches.into_iter().map(|(_, row)| row).collect(), 8)
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let rows = tree(&[("cat_id", &id.to_string())])?;
    let row = rows
        .iter()
        .find(|row| row["id"] == id && root_of(row) == Some(id))
        .ok_or("not_found")?;
    card(row, id).ok_or("parse_error")
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let root = work_id(v)?;
    let rows = tree(&[("cat_id", &root.to_string()), ("recursive", "true")])?;
    let mut out = Vec::new();
    for row in rows.iter().filter(|row| root_of(row) == Some(root)) {
        let Some(id) = row["id"].as_u64() else {
            continue;
        };
        let Some(count) = row["nb_images"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
        else {
            continue;
        };
        if count == 0 {
            continue;
        }
        let title = row["name_raw"]
            .as_str()
            .or_else(|| row["name"].as_str())
            .ok_or("parse_error")?;
        let page_count = count.div_ceil(CHUNK);
        for i in 0..page_count {
            out.push(C {
                id: format!("{CHAPTER}{root}:{id}:{}", i + 1),
                title: if page_count == 1 {
                    title.into()
                } else {
                    format!("{title} · {}/{page_count}", i + 1)
                },
                url: album_url(row),
                order: out.len(),
                count: Some((count - i * CHUNK).min(CHUNK)),
            });
        }
    }
    Ok(out)
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let raw = chapter.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let mut parts = raw.split(':');
    let root = parts.next().and_then(positive).ok_or("invalid_request")?;
    let album = parts.next().and_then(positive).ok_or("invalid_request")?;
    let i = parts
        .next()
        .and_then(positive)
        .filter(|n| *n <= 2048)
        .ok_or("invalid_request")?;
    if parts.next().is_some() {
        return Err("invalid_request");
    }
    let album = album.to_string();
    let rows = tree(&[("cat_id", &album)])?;
    if !rows.iter().any(|row| {
        row["id"].as_u64().is_some_and(|n| n.to_string() == album) && root_of(row) == Some(root)
    }) {
        return Err("not_found");
    }
    let payload = api(
        "pwg.categories.getImages",
        &[
            ("cat_id", &album),
            ("page", &(i - 1).to_string()),
            ("per_page", &CHUNK.to_string()),
        ],
    )?;
    let data = &payload["result"];
    if data["paging"]["page"] != i - 1 {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    Ok(data["images"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|im| {
            let id = im["id"].as_u64()?;
            let url = picture(im["element_url"].as_str()?)?;
            seen.insert(id).then_some((id, url))
        })
        .enumerate()
        .map(|(i, (id, u))| page_value(chapter, &id.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
