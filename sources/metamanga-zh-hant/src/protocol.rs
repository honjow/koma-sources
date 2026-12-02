const API: &str = "https://api.metamanga.ai/api/v1";
const WORK: &str = "metamanga:work:";
const CHAPTER: &str = "metamanga:chapter:";
const VERSION: &str = "metamanga:version:";
const FORMATS: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("serialized", "format.serial"),
    ("one_shot", "format.single"),
];

// The public comic-categories catalogue supplies stable IDs and site labels.
// Keep listings usable without a separate taxonomy request during browse startup.
const GENRES: &[(&str, &str)] = &[
    ("1", "冒險"),
    ("2", "奇幻"),
    ("3", "校園"),
    ("4", "搞笑"),
    ("5", "戀愛"),
    ("6", "懸疑"),
    ("7", "科幻"),
    ("8", "日常"),
];

fn listings(r: &[u8]) -> Result<Value> {
    let mut rows = vec![listing(r, "catalog", "listing.catalog")?];
    for &(id, key) in &FORMATS[1..] {
        rows.push(listing(r, id, key)?);
    }
    for &(id, name) in GENRES {
        rows.push(json!({
            "id": format!("genre:{id}"), "name": name,
            "supportsPaging": true, "supportsFilters": false
        }));
    }
    Ok(json!({"listings": rows}))
}

fn data(url: &str) -> Result<Value> {
    let mut reply: Value = serde_json::from_str(&http(url)?).map_err(|_| "parse_error")?;
    if reply["code"] != 0 || reply["data"].is_null() {
        return Err("parse_error");
    }
    Ok(reply["data"].take())
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut opts = vec![json!({"value":"","label":label(r,"filter.all")?})];
    let categories = data(&format!("{API}/comic-categories"))?;
    for c in categories["items"].as_array().ok_or("parse_error")? {
        if let (Some(id), Some(name)) = (positive_id(&c["id"]), c["name"].as_str()) {
            if !name.trim().is_empty() {
                opts.push(json!({"value":id.to_string(),"label":name}));
            }
        }
    }
    let publication = FORMATS
        .iter()
        .map(|(id, key)| Ok(json!({"value":id,"label":label(r,key)?})))
        .collect::<Result<Vec<_>>>()?;
    Ok(search_filters(vec![
        json!({"type":"select","id":"genre","name":label(r,"filter.category")?,"scope":"search","default":"","options":opts}),
        json!({"type":"select","id":"format","name":label(r,"filter.format")?,"scope":"search","default":"","options":publication}),
    ]))
}

fn age_allowed(row: &Value) -> bool {
    matches!(
        row["age_group_restriction"].as_str(),
        Some("teenager" | "young_adult")
    )
}

fn positive_id(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n > 0)
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    let path = u.path();
    (u.fragment().is_none()
        && (path.starts_with("/comics/") || path.starts_with("/tmp/uploads/"))
        && is_picture(&u))
    .then_some(u)
}

fn work_item(row: &Value) -> Option<Value> {
    if !age_allowed(row) {
        return None;
    }
    let id = positive_id(&row["id"])?;
    let title = row["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let image = row["cover_url"].as_str().and_then(picture);
    let mut m = item(
        &format!("{WORK}{id}"),
        title,
        image.as_ref().map_or("", Url::as_str),
    );
    m["url"] = json!(format!("{BASE}/comic/{id}"));
    if let Some(a) = row["creator_name"]
        .as_str()
        .filter(|a| !a.trim().is_empty())
    {
        m["authors"] = json!([a.trim()]);
    }
    let tags = row["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["name"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    m["tags"] = json!(tags);
    m["status"] = json!(match (
        row["publication_type"].as_str(),
        row["serialization_status"].as_str()
    ) {
        (Some("one_shot"), _) | (_, Some("completed")) => "completed",
        (_, Some("ongoing")) => "ongoing",
        _ => "unknown",
    });
    Some(m)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let (query, publication, genre) = if search {
        (
            args["query"].as_str().unwrap_or("").trim(),
            port_support::filter(args, "format", FORMATS)?,
            args["filters"]["genre"].as_str().unwrap_or(""),
        )
    } else {
        match args["listingId"].as_str() {
            None | Some("catalog") => ("", "", ""),
            Some(format @ ("serialized" | "one_shot")) => ("", format, ""),
            Some(id) => {
                let genre = id.strip_prefix("genre:").ok_or("invalid_request")?;
                if !GENRES.iter().any(|&(id, _)| id == genre) {
                    return Err("invalid_request");
                }
                ("", "", genre)
            }
        }
    };
    let category = if genre.is_empty() {
        None
    } else {
        Some(positive(genre).ok_or("invalid_request")?)
    };
    let route = if query.is_empty() {
        "comics"
    } else {
        "comics/search"
    };
    let mut url = Url::parse(&format!("{API}/{route}")).map_err(|_| "internal_error")?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs
            .append_pair("page", &page.to_string())
            .append_pair("page_size", "12");
        if let Some(id) = category {
            pairs.append_pair("category_id", &id.to_string());
        }
        if !query.is_empty() {
            pairs.append_pair("keyword", query);
        }
        if !publication.is_empty() {
            pairs.append_pair("publication_type", publication);
        }
    }
    let value = data(url.as_str())?;
    let rows = value["items"].as_array().ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let items = rows
        .iter()
        .filter(|row| {
            (publication.is_empty() || row["publication_type"] == publication)
                && category.is_none_or(|id| {
                    row["categories"].as_array().is_some_and(|categories| {
                        categories.iter().any(|c| c["id"].as_u64() == Some(id))
                    })
                })
                && positive_id(&row["id"]).is_some_and(|id| seen.insert(id))
        })
        .filter_map(work_item)
        .collect();
    let more = value["pagination"]["total_pages"]
        .as_u64()
        .is_some_and(|total| total > page as u64);
    Ok(list_out(items, more.then_some(page + 1)))
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn load_work(id: u64) -> Result<Value> {
    let work = data(&format!("{API}/comics/{id}"))?;
    if positive_id(&work["id"]) != Some(id) || !age_allowed(&work) {
        return Err("not_found");
    }
    Ok(work)
}

fn details(v: &Value) -> Result<Value> {
    let row = load_work(work_id(v)?)?;
    let mut m = work_item(&row).ok_or("parse_error")?;
    if let Some(description) = row["description"].as_str() {
        m["description"] = json!(description);
    }
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work_id(v)?;
    let work = load_work(id)?;
    let serialized = match work["publication_type"].as_str() {
        Some("serialized") => true,
        Some("one_shot") => false,
        _ => return Err("parse_error"),
    };
    let mut rows;
    if serialized {
        rows = Vec::new();
        // The reader's public endpoint provides the complete serial order.
        // Pagination is bounded and positions span all upstream pages.
        for page in 1..=100 {
            let part = data(&format!(
                "{API}/comics/{id}/chapters?page={page}&page_size=40"
            ))?;
            let slice = part["items"].as_array().ok_or("parse_error")?;
            rows.extend(slice.iter().cloned());
            let end = part["pagination"]["total_pages"]
                .as_u64()
                .ok_or("parse_error")?;
            if slice.is_empty() || end <= page {
                break;
            }
            if page == 100 {
                return Err("result_too_large");
            }
        }
    } else {
        rows = work["versions"].as_array().cloned().ok_or("parse_error")?;
    }
    let mut seen = BTreeSet::new();
    let mut chapters = Vec::new();
    for (order, row) in rows.iter().enumerate() {
        let Some(cid) = positive_id(&row["id"]).filter(|cid| seen.insert(*cid)) else {
            continue;
        };
        let Some(count) = positive_id(&row["page_count"]).filter(|n| *n <= 2000) else {
            continue;
        };
        if serialized && (row["status"] != "published" || row["comic_id"].as_u64() != Some(id)) {
            continue;
        }
        let (key, url, title) = if serialized {
            let title = row["title"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("章節");
            let title = row["chapter_number"]
                .as_u64()
                .map_or_else(|| title.to_string(), |n| format!("第{n}話 · {title}"));
            (
                format!("{CHAPTER}{id}:{cid}"),
                format!("{BASE}/comic/{id}/chapter/{cid}"),
                title,
            )
        } else {
            let title = row["version_number"].as_str().unwrap_or("版本").to_string();
            (
                format!("{VERSION}{id}:{cid}"),
                format!("{BASE}/comic/{id}/version/{cid}"),
                title,
            )
        };
        chapters.push(C {
            id: key,
            url,
            title,
            order,
            count: Some(count as usize),
            version: !serialized,
        });
    }
    sort_chapters(v, &mut chapters)?;
    Ok(chapters)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (key, version) = if let Some(value) = id.strip_prefix(CHAPTER) {
        (value, false)
    } else if let Some(value) = id.strip_prefix(VERSION) {
        (value, true)
    } else {
        return Err("invalid_request");
    };
    let (work, cid) = key.split_once(':').ok_or("invalid_request")?;
    let (work, cid) = positive(work).zip(positive(cid)).ok_or("invalid_request")?;
    let catalogue = load_work(work)?;
    if version {
        if catalogue["publication_type"] != "one_shot"
            || !catalogue["versions"]
                .as_array()
                .is_some_and(|rows| rows.iter().any(|row| row["id"].as_u64() == Some(cid)))
        {
            return Err("not_found");
        }
    } else if catalogue["publication_type"] != "serialized" {
        return Err("not_found");
    }
    let route = if version {
        "comic-versions"
    } else {
        "chapters"
    };
    let chapter = data(&format!("{API}/{route}/{cid}"))?;
    if chapter["id"].as_u64() != Some(cid)
        || chapter["comic_id"].as_u64() != Some(work)
        || (!version && chapter["status"] != "published")
    {
        return Err("not_found");
    }
    let raw = chapter["pages"].as_array().ok_or("chapter_unavailable")?;
    let mut rows = Vec::new();
    for p in raw.iter() {
        let no = positive_id(&p["page_number"]).ok_or("parse_error")?;
        let url = p["image_url"]
            .as_str()
            .and_then(picture)
            .ok_or("chapter_unavailable")?;
        rows.push((no, url));
    }
    rows.sort_unstable_by_key(|(number, _)| *number);
    if rows.windows(2).any(|p| p[0].0 == p[1].0) {
        return Err("parse_error");
    }
    Ok(rows
        .into_iter()
        .enumerate()
        .map(|(i, (number, url))| page_value(id, &number.to_string(), i, url.as_str()))
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    host == "img.metamanga.ai"
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
