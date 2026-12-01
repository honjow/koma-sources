const HOST: &str = "comic-porta.com";
const PAGE_SIZE: usize = 10;

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn site(raw: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, raw)?;
    if u.scheme() != "https"
        || u.host_str() != Some(HOST)
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u)
}

fn identifier(s: &str, numeric: bool) -> Result<&str> {
    let valid = !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| {
            if numeric {
                b.is_ascii_digit()
            } else {
                b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')
            }
        });
    valid.then_some(s).ok_or("invalid_request")
}

fn key<'a>(u: &'a Url, prefix: &str, numeric: bool) -> Result<&'a str> {
    let s = u
        .path()
        .strip_prefix(prefix)
        .ok_or("invalid_request")?
        .trim_end_matches('/');
    identifier(s, numeric)
}

fn picture(raw: &str) -> Result<Url> {
    let u = site(raw)?;
    if (!u.path().starts_with("/wp-content/uploads/") && !u.path().starts_with("/p_data/"))
        || !is_picture(&u)
        || u.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"latest","listing.latest")?,listing(r,"catalog","listing.catalog")?]}),
    )
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn cards(doc: &Node, selector: &str, recent_only: bool) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for n in doc.all(selector)? {
        if recent_only
            && n.one(".update")
                .and_then(|p| p.text().ok())
                .is_none_or(|t| t.is_empty())
        {
            continue;
        }
        let a = n.one(".title a[href]").or_else(|| n.one("a[href]"));
        let Some(link) = a else { continue };
        let Ok(url) = link.attr("href").and_then(|s| site(&s)) else {
            continue;
        };
        let Ok(id) = key(&url, "/series/", true) else {
            continue;
        };
        let title = n
            .one(".title")
            .and_then(|n| n.text().ok())
            .unwrap_or_default();
        if title.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        let cover = n
            .one("img[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s).ok());
        let mut row = item(
            &format!("cp:{id}"),
            &title,
            cover.as_ref().map_or("", Url::as_str),
        );
        row["url"] = json!(url.as_str());
        if n.one(".balloon")
            .and_then(|n| n.text().ok())
            .is_some_and(|t| t.contains("完結"))
        {
            row["status"] = json!("completed");
        };
        rows.push(row);
    }
    Ok(rows)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let q = args["query"].as_str().unwrap_or("").trim();
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let rows = if search && !q.is_empty() {
        let mut u = site("/")?;
        u.query_pairs_mut().append_pair("s", q);
        let doc = Node::parse(&http(u.as_str())?)?;
        cards(&doc, ".series-list > ul > li", false)?
    } else {
        let list = if search {
            "latest"
        } else {
            args["listingId"].as_str().unwrap_or("latest")
        };
        match list {
            "latest" => cards(
                &Node::parse(&http(BASE)?)?,
                "#lineup .lineup-list > ul > li",
                true,
            )?,
            "catalog" => cards(
                &Node::parse(&http(&format!("{BASE}/series/"))?)?,
                ".series-list > ul > li",
                false,
            )?,
            _ => return Err("invalid_request"),
        }
    };
    // The publisher already emits the complete list in the HTML. Its more
    // button reveals existing rows and the apparent /page/2 repeats page one.
    let offset = (page - 1) * PAGE_SIZE;
    let next = (offset + PAGE_SIZE < rows.len()).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(offset).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn home(r: &[u8]) -> Result<Value> {
    let doc = Node::parse(&http(BASE)?)?;
    let catalogue = cards(&doc, "#lineup .lineup-list > ul > li", false)?;
    let mut picks = Vec::new();
    let mut seen = BTreeSet::new();
    for a in doc.all("#pickup .swiper-slide > a[href]")? {
        let Ok(url) = a.attr("href").and_then(|s| site(&s)) else {
            continue;
        };
        let Ok(id) = key(&url, "/series/", true) else {
            continue;
        };
        let tag = format!("cp:{id}");
        if !seen.insert(tag.clone()) {
            continue;
        }
        if let Some(row) = catalogue
            .iter()
            .find(|item| item["id"].as_str() == Some(tag.as_str()))
        {
            let mut row = row.clone();
            if let Some(cover) = a
                .one("img[src]")
                .and_then(|n| n.attr("src").ok())
                .and_then(|s| picture(&s).ok())
            {
                row["cover"] = crate::cover(cover.as_str());
            }
            picks.push(row);
        }
    }
    let recent = cards(&doc, "#lineup .lineup-list > ul > li", true)?;
    let mut sections = Vec::new();
    for (id, title, list, mut rows) in [
        ("picks", "home.picks", "catalog", picks),
        ("latest", "listing.latest", "latest", recent),
    ] {
        rows.truncate(10);
        if !rows.is_empty() {
            sections.push(json!({"id":id,"title":label(r,title)?,"kind":"mangaList","listingId":list,"items":rows}));
        }
    }
    Ok(json!({"sections":sections}))
}

fn series(id: &str) -> Result<(Url, Node)> {
    let key = identifier(id.strip_prefix("cp:").ok_or("invalid_request")?, true)?;
    let u = site(&format!("/series/{key}/"))?;
    let doc = Node::parse(&http(u.as_str())?)?;
    Ok((u, doc))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (u, n) = series(id)?;
    let head = n.require("#series-header")?;
    let title = head.require(".title")?.text()?;
    let img = head
        .one(".cover img[src]")
        .and_then(|n| n.attr("src").ok())
        .and_then(|s| picture(&s).ok());
    let mut row = item(id, &title, img.as_ref().map_or("", Url::as_str));
    row["url"] = json!(u.as_str());
    if let Some(author) = head
        .one(".authors")
        .and_then(|n| n.text().ok())
        .filter(|s| !s.is_empty())
    {
        row["authors"] = json!([author]);
    }
    if let Some(desc) = n
        .one("meta[property='og:description']")
        .and_then(|n| n.attr("content").ok())
    {
        row["description"] = json!(desc);
    }
    Ok(row)
}

fn chapter_rows(doc: &Node, work: &str) -> Result<Vec<C>> {
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    // Promoted latest and first-episode cards sit before the ascending
    // catalogue. Use them only for public readers missing from the catalogue.
    let mut entries = doc.all(".episode-list .episode")?;
    entries.extend(doc.all("#contents a[href*='/p_data/']")?);
    for n in entries {
        let a = if n.attr("href").is_ok() {
            None
        } else {
            n.one(".episode-btn a[href]")
        };
        let source = a.as_ref().unwrap_or(&n);
        let Ok(url) = source.attr("href").and_then(|s| site(&s)) else {
            continue;
        };
        let Ok(ep) = key(&url, "/p_data/", false) else {
            continue;
        };
        if !url.path().ends_with('/') || url.query().is_some() {
            continue;
        }
        let Some(title) = n.one(".title").and_then(|p| p.text().ok()) else {
            continue;
        };
        let text = n.text()?;
        if text.contains("無料公開終了")
            || text.contains("無料公開は終了")
            || !seen.insert(ep.to_string())
        {
            continue;
        }
        result.push(C {
            id: format!("cpg:{work}:{ep}"),
            title,
            url: url.into(),
            order: result.len(),
            count: None,
        });
    }
    Ok(result)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (_, n) = series(id)?;
    chapter_rows(&n, id.strip_prefix("cp:").ok_or("invalid_request")?)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (work, ep) = id
        .strip_prefix("cpg:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    identifier(work, true)?;
    identifier(ep, false)?;
    let (_, doc) = series(&format!("cp:{work}"))?;
    let url = chapter_rows(&doc, work)?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or("chapter_locked")?
        .url;
    let reader = Node::parse(&http(&url)?)?;
    let prefix = format!("/p_data/{ep}/data/");
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for n in reader.all("#content [data-ptimg]")? {
        let u = site(port_support::absolute(&url, &n.attr("data-ptimg")?)?.as_str())?;
        if !u.path().starts_with(&prefix)
            || !u.path().ends_with(".ptimg.json")
            || !seen.insert(u.to_string())
        {
            return Err("parse_error");
        }
        let i = rows.len();
        rows.push(page_value(id, &i.to_string(), i, u.as_str()));
    }
    if rows.is_empty() {
        return Err("chapter_locked");
    }
    Ok(rows)
}

fn image_request(v: &Value, r: &[u8]) -> Result<Value> {
    let u = site(args_id(v, "url")?)?;
    let Some((ep, rest)) = u
        .path()
        .strip_prefix("/p_data/")
        .and_then(|s| s.split_once("/data/"))
    else {
        let im = picture(u.as_str())?;
        if !im.path().starts_with("/wp-content/uploads/") {
            return Err("invalid_request");
        }
        return Ok(json!({"url":im.as_str(),"method":"GET","headers":image_headers()}));
    };
    identifier(ep, false)?;
    let number = rest.strip_suffix(".ptimg.json").ok_or("invalid_request")?;
    identifier(number, true)?;
    if u.query().is_some() || u.fragment().is_some() {
        return Err("invalid_request");
    }
    if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
        return Err("host_feature_required");
    }
    let j: Value = serde_json::from_str(&http(u.as_str())?).map_err(|_| "parse_error")?;
    if j["ptimg-version"] != 1 {
        return Err("parse_error");
    }
    let view = j["views"]
        .as_array()
        .filter(|a| a.len() == 1)
        .ok_or("parse_error")?
        .first()
        .ok_or("parse_error")?;
    if !view["width"].is_u64() || !view["height"].is_u64() || !view["coords"].is_array() {
        return Err("parse_error");
    }
    let filename = j["resources"]["i"]["src"].as_str().ok_or("parse_error")?;
    let im = picture(port_support::absolute(u.as_str(), filename)?.as_str())?;
    if im.path().rsplit_once('/').map(|x| x.0) != u.path().rsplit_once('/').map(|x| x.0)
        || !im.path().ends_with(".jpg")
    {
        return Err("parse_error");
    }
    let cfg=serde_json::to_string(&json!({"mode":"ptimg","width":view["width"],"height":view["height"],"coords":view["coords"]})).map_err(|_|"parse_error")?;
    Ok(
        json!({"url":im.as_str(),"method":"GET","headers":image_headers(),"requiredImageDecode":{"kind":"wasm_image_v1","pixels":cfg}}),
    )
}
