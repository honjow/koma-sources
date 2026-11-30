const MANGA_PREFIX: &str = "fantuan:work:";
const CHAPTER_PREFIX: &str = "fantuan:chapter:";
const PAGE_SIZE: usize = 12;
const STATUSES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("serial", "status.ongoing"),
    ("finished", "status.completed"),
];

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"popular","listing.popular")?, listing(r,"latest","listing.latest")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    let options = STATUSES
        .iter()
        .map(|(value, key)| Ok(json!({"value":value,"label":label(r,key)?})))
        .collect::<Result<Vec<_>>>()?;
    Ok(search_filters(
        r,
        vec![
            json!({"type":"select","id":"status","name":label(r,"filter.status")?,"scope":"search","default":"","options":options}),
        ],
    ))
}

fn site_url(path: &str) -> Result<Url> {
    port_support::absolute(BASE, path)
}

fn asset_url(raw: &str) -> Option<Url> {
    image_url(site_url(raw).ok()?.as_str())
        .ok()
        .filter(|url| is_picture(url) && url.fragment().is_none())
}

fn status(mark: &str) -> &str {
    match mark.trim() {
        "連載中" | "连载中" => "ongoing",
        "已完結" | "已完结" | "完結" | "完结" => "completed",
        _ => "unknown",
    }
}

fn work_no(path: &str) -> Option<u64> {
    positive(path.strip_prefix("/cartoon/")?)
}

fn card(row: &Node) -> Option<Value> {
    let onclick = row.attr("onclick").unwrap_or_default();
    let href = onclick
        .strip_prefix("location.href='")
        .and_then(|s| s.strip_suffix('\''));
    let id = href
        .and_then(work_no)
        .or_else(|| work_no(&attr(row, "a[href]", "href")))?;
    let title = text(row, "h4,.cartoon_box_title");
    if title.is_empty() {
        return None;
    }
    let image = asset_url(&attr(row, "img", "src"));
    let mut result = item(
        &format!("{MANGA_PREFIX}{id}"),
        &title,
        image.as_ref().map_or("", Url::as_str),
    );
    let author = text(row, ".truncate,.carton_box_course");
    if !author.is_empty() {
        result["authors"] = json!([author]);
    }
    result["status"] = json!(status(&text(row, ".cartoon_left_bottom_left")));
    Some(result)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let query = args["query"].as_str().unwrap_or("").trim();
    let filter = if search {
        port_support::filter(args, "status", STATUSES)?
    } else {
        ""
    };
    // The provider serves up to 24 cards. Split each provider page in two
    // without letting a keyword/status intersection continue through empty pages.
    let remote = (page - 1) / 2 + 1;
    let second = (page - 1) % 2 != 0;
    let url = if search && !query.is_empty() {
        let mut url = site_url("/cartoon/search")?;
        url.query_pairs_mut()
            .append_pair("query", query)
            .append_pair("pi", &remote.to_string());
        url
    } else if search {
        let mut url = site_url("/category/cartoon")?;
        url.query_pairs_mut()
            .append_pair("vip", "free")
            .append_pair("pi", &remote.to_string());
        if !filter.is_empty() {
            url.query_pairs_mut().append_pair("finish", filter);
        }
        url
    } else {
        let path = match args["listingId"].as_str() {
            Some("popular") | None => "/cartoon/rank",
            Some("latest") => "/cartoon/update",
            _ => return Err("invalid_request"),
        };
        site_url(&format!("{path}/{remote}"))?
    };
    let tree = Node::parse(&http(url.as_str())?)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for row in tree.all(".mainlist .io")? {
        if let Some(value) = card(&row) {
            let matches = !search
                || query.is_empty()
                || match filter {
                    "serial" => value["status"] == "ongoing",
                    "finished" => value["status"] == "completed",
                    _ => true,
                };
            if matches && seen.insert(value["id"].as_str().ok_or("parse_error")?.to_string()) {
                rows.push(value);
            }
        }
    }
    let has_after = !attr(&tree, ".next[data-next]", "data-next").is_empty();
    if rows.len() > PAGE_SIZE && !second {
        rows.truncate(PAGE_SIZE);
        return Ok(list_out(rows, Some(page + 1)));
    }
    if second {
        rows = rows.into_iter().skip(PAGE_SIZE).take(PAGE_SIZE).collect();
    }
    let next = if has_after {
        Some(if second { page + 1 } else { page + 2 })
    } else {
        None
    };
    Ok(list_out(rows, next))
}

fn manga_id(v: &Value) -> Result<u64> {
    positive(
        args_id(v, "mangaId")?
            .strip_prefix(MANGA_PREFIX)
            .ok_or("invalid_request")?,
    )
    .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let id = manga_id(v)?;
    let url = site_url(&format!("/cartoon/{id}"))?;
    let tree = Node::parse(&http(url.as_str())?)?;
    let title = tree.require(".cartoon_title")?.text()?;
    let author = text(&tree, ".cartoon_course");
    let author = author.trim_start_matches("作者：").trim();
    let cover_raw = attr(&tree, ".cartoon_cover img,.cartoon-cover img", "src");
    let cover_raw = if cover_raw.is_empty() {
        attr(&tree, "img.vg", "src")
    } else {
        cover_raw
    };
    let image = asset_url(&cover_raw);
    let mut m = item(
        &format!("{MANGA_PREFIX}{id}"),
        &title,
        image.as_ref().map_or("", Url::as_str),
    );
    m["description"] = json!(text(&tree, ".cartoon_desc"));
    m["authors"] = json!(if author.is_empty() {
        vec![]
    } else {
        vec![author]
    });
    m["status"] = json!(status(&text(&tree, ".cartoon_left_bottom_detail")));
    let tags = tree
        .all(".template13_left_tag")?
        .into_iter()
        .filter_map(|n| n.text().ok().filter(|s| !s.is_empty()))
        .collect::<Vec<_>>();
    m["tags"] = json!(tags);
    m["url"] = json!(url.as_str());
    Ok(m)
}

fn chapter_info(work: u64) -> Result<Vec<Value>> {
    let mut headers = image_headers();
    headers["Accept"] = json!("application/json");
    headers["Content-Type"] = json!("application/x-www-form-urlencoded");
    let body = port_support::request(
        &format!("{BASE}/ApiChapter/CartoonChapterList"),
        "POST",
        headers,
        Some(&format!("cartoonid={work}")),
    )?;
    let value: Value = serde_json::from_str(&body).map_err(|_| "parse_error")?;
    if value["state"] != true {
        return Err("chapter_unavailable");
    }
    value["data"].as_array().cloned().ok_or("parse_error")
}

fn free(row: &Value) -> bool {
    row["isvip"].as_u64() == Some(0) && row["isUnlocked"].as_bool() == Some(true)
}

fn page_count(row: &Value) -> Option<usize> {
    let count = row["piccount"].as_u64()?;
    (1..=1000).contains(&count).then_some(count as usize)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let work = manga_id(v)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, row) in chapter_info(work)?.into_iter().enumerate() {
        let Some(cid) = row["id"].as_u64().filter(|n| *n != 0) else {
            continue;
        };
        let Some(count) = page_count(&row).filter(|_| free(&row) && seen.insert(cid)) else {
            continue;
        };
        let number = row["idx"].as_u64().unwrap_or(index as u64 + 1);
        let title = row["name"].as_str().unwrap_or("").trim();
        rows.push(C {
            id: format!("{CHAPTER_PREFIX}{work}:{cid}"),
            url: format!("{BASE}/cartoon/{work}/{cid}"),
            title: if title.is_empty() {
                number.to_string()
            } else {
                format!("{number} · {title}")
            },
            order: index,
            count: Some(count),
        });
    }
    sort_chapters(v, &mut rows)?;
    Ok(rows)
}

fn chapter_id(id: &str) -> Result<(u64, u64)> {
    let path = id.strip_prefix(CHAPTER_PREFIX).ok_or("invalid_request")?;
    let (work, chapter) = path.split_once(':').ok_or("invalid_request")?;
    positive(work)
        .zip(positive(chapter))
        .ok_or("invalid_request")
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (work, chapter) = chapter_id(id)?;
    let info = chapter_info(work)?;
    let row = info
        .iter()
        .find(|row| row["id"].as_u64() == Some(chapter))
        .ok_or("not_found")?;
    if !free(row) {
        return Err("chapter_locked");
    }
    let count = page_count(row).ok_or("chapter_unavailable")?;
    Ok((1..=count)
        .map(|n| {
            // Provider chapter metadata supplies the count. /N starts at image N;
            // the reader launches the per-page resolution, never a chapter scan.
            page_value(
                id,
                &n.to_string(),
                n - 1,
                &format!("{BASE}/cartoon/{work}/{chapter}/{n}#koma-page"),
            )
        })
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "earl123.com" | "store.earl123.com")
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page")
        && url.host_str() == Some("earl123.com")
        && url.query().is_none()
    {
        let mut segments = url
            .path()
            .strip_prefix("/cartoon/")
            .ok_or("invalid_request")?
            .split('/');
        let fields = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        );
        let (Some(work), Some(chapter), Some(n), None) = fields else {
            return Err("invalid_request");
        };
        if positive(work).is_none()
            || positive(chapter).is_none()
            || !positive(n).is_some_and(|n| n <= 1000)
        {
            return Err("invalid_request");
        }
        url.set_fragment(None);
        let tree = Node::parse(&http(url.as_str())?)?;
        url = asset_url(&attr(&tree, "img.cartoon_detail_img", "src"))
            .ok_or("chapter_unavailable")?;
    } else if url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
