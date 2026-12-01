const READER: &str = "https://smacmag.net";
const AWARDS: [(&str, &str); 3] = [
    ("", "filter.all"),
    ("gp", "filter.gp"),
    ("excellence", "filter.excellence"),
];
const PAGE_SIZE: usize = 20;

fn allowed_image_host(host: &str) -> bool {
    matches!(
        host,
        "s3.ap-northeast-1.amazonaws.com" | "data2.smacmag.net"
    )
}

fn picture(raw: &str) -> Result<Url> {
    let raw = Url::parse(raw).map_err(|_| "invalid_request")?;
    if raw.scheme() != "https"
        || raw.port().is_some()
        || !raw.username().is_empty()
        || raw.password().is_some()
        || raw.query().is_some()
        || raw.fragment().is_some()
    {
        return Err("invalid_request");
    }
    // The official viewer uses Amazon's dashed regional hostname. The
    // current regional hostname serves the same public bucket and keys.
    let path = match raw.host_str() {
        Some("s3-ap-northeast-1.amazonaws.com" | "s3.ap-northeast-1.amazonaws.com") => {
            raw.path().strip_prefix("/data.smacmag.net")
        }
        Some("data2.smacmag.net") => Some(raw.path()),
        _ => None,
    }
    .ok_or("invalid_request")?;
    if !path.starts_with("/entries/h/") && !path.starts_with("/_images/thumbnail/") {
        return Err("invalid_request");
    }
    let url = image_url(&format!(
        "https://s3.ap-northeast-1.amazonaws.com/data.smacmag.net{path}"
    ))?;
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn slug(s: &str) -> Result<&str> {
    let s = s.trim_end_matches('/');
    let mut parts = s.split('/');
    for _ in 0..2 {
        let valid = parts.next().is_some_and(|seg| {
            !seg.is_empty()
                && seg.len() <= 200
                && seg
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        });
        if !valid {
            return Err("invalid_request");
        }
    }
    if parts.next().is_some_and(|seg| {
        seg.is_empty() || seg.len() > 12 || !seg.bytes().all(|c| c.is_ascii_digit())
    }) || parts.next().is_some()
    {
        return Err("invalid_request");
    }
    Ok(s)
}

fn work_link(value: &str) -> Result<(Url, String)> {
    let url = Url::parse(value).map_err(|_| "parse_error")?;
    if url.scheme() != "https"
        || url.host_str() != Some("smacmag.net")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.query().is_some()
    {
        return Err("parse_error");
    }
    let id = slug(url.path().strip_prefix("/v/").ok_or("parse_error")?)?.to_string();
    Ok((url, id))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "latest", "listing.awards")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, AWARDS[0].1)?;
    let gp = label(r, AWARDS[1].1)?;
    let ex = label(r, AWARDS[2].1)?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "award",
            &label(r, "filter.award")?,
            "search",
            &[("", &all), ("gp", &gp), ("excellence", &ex)]
        )],
    ))
}

fn archive() -> Result<Value> {
    let data = http(&format!("{BASE}/awards/awards.json"))?;
    serde_json::from_str(&data).map_err(|_| "parse_error")
}

fn award_matches(filter: &str, award: &str) -> bool {
    match filter {
        "gp" => matches!(award, "grandprix" | "gp-runnerup"),
        "excellence" => matches!(award, "excellence" | "excellence-runnerup"),
        _ => true,
    }
}

fn cards(data: &Value, q: &str, award_filter: &str) -> Result<Vec<Value>> {
    let mut rounds: Vec<_> = data["rounds"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .collect();
    // Match official awards.js: newest year first, then newest round.
    rounds.sort_by_key(|r| core::cmp::Reverse((r["year"].as_u64(), r["round"].as_u64())));
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for round in rounds {
        for work in round["works"].as_array().into_iter().flatten() {
            let title = work["title"].as_str().unwrap_or("").trim();
            let author = work["author"].as_str().unwrap_or("").trim();
            let award = work["award"].as_str().unwrap_or("");
            if title.is_empty()
                || !award_matches(award_filter, award)
                || (!title.to_lowercase().contains(q) && !author.to_lowercase().contains(q))
            {
                continue;
            }
            let Ok((url, sid)) = work_link(work["url"].as_str().unwrap_or("")) else {
                continue;
            };
            if !seen.insert(sid.clone()) {
                continue;
            }
            let cover = work["thumbnail"].as_str().and_then(|src| picture(src).ok());
            let mut row = item(
                &format!("sma:{sid}"),
                title,
                cover.as_ref().map_or("", Url::as_str),
            );
            if !author.is_empty() {
                row["authors"] = json!([author]);
            }
            let round_name = round["roundName"].as_str().unwrap_or("");
            let country = work["country"].as_str().unwrap_or("");
            let tags: Vec<_> = [round_name, award, country]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect();
            row["tags"] = json!(tags);
            row["url"] = json!(url.as_str());
            row["status"] = json!("completed");
            row["description"] = json!(round_name);
            result.push(row);
        }
    }
    Ok(result)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let filter = if search {
        port_support::filter(args, "award", &AWARDS)?
    } else {
        ""
    };
    let q = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let rows = cards(&archive()?, &q, filter)?;
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn details(v: &Value) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    slug(mid.strip_prefix("sma:").ok_or("invalid_request")?)?;
    cards(&archive()?, "", "")?
        .into_iter()
        .find(|row| row["id"] == mid)
        .ok_or("not_found")
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let work = details(v)?;
    let id = args_id(v, "mangaId")?
        .strip_prefix("sma:")
        .ok_or("invalid_request")?;
    let url = work["url"].as_str().ok_or("parse_error")?.to_string();
    let title = work["title"].as_str().ok_or("parse_error")?.to_string();
    Ok(alloc::vec![C {
        id: format!("sma-ch:{id}"),
        title,
        url,
        order: 0,
        count: None
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let key = slug(id.strip_prefix("sma-ch:").ok_or("invalid_request")?)?;
    let url = format!("{READER}/v/{key}/?reso=h");
    let doc = Node::parse(&http(&url)?)?;
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();
    for img in doc.all(".swiper-slide img[data-src]")? {
        let src = img.attr("data-src")?;
        // The reader inserts a start image, blank and thanks slides.
        // They are site navigation, outside the /entries/h/ artwork path.
        if !src.contains("/entries/h/") {
            continue;
        }
        let url = picture(&src)?;
        if seen.insert(url.to_string()) {
            pages.push(page_value(
                id,
                &pages.len().to_string(),
                pages.len(),
                url.as_str(),
            ));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
