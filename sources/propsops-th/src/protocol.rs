const WORK: &str = "propsops:work:";
const CHAPTER: &str = "propsops:chapter:";
const ARCHIVE: &str = "https://propsops.com/gallery/all/";
const PAGE_SIZE: usize = 10;
const YEARS: core::ops::RangeInclusive<u16> = 2001..=2026;

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.gallery")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut options = vec![json!({"value":"","label":label(r,"filter.all")?})];
    options.extend(
        YEARS
            .rev()
            .map(|year| json!({"value":year.to_string(),"label":year.to_string()})),
    );
    Ok(search_filters(
        r,
        vec![
            json!({"type":"select","id":"year","name":label(r,"filter.year")?,"scope":"search","default":"","options":options}),
        ],
    ))
}

fn event_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/gallery/") else {
        return false;
    };
    let Some((year, name)) = rest.split_once('/') else {
        return false;
    };
    if year.len() != 4
        || !year
            .parse::<u16>()
            .is_ok_and(|year| (2001..=2100).contains(&year))
    {
        return false;
    }
    let Some(name) = name.strip_suffix('/').or_else(|| name.strip_suffix(".php")) else {
        return false;
    };
    !name.is_empty()
        && name.len() < 180
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn site_path(v: &Value) -> Result<&str> {
    let path = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .ok_or("invalid_request")?;
    event_path(path).then_some(path).ok_or("invalid_request")
}

fn asset(raw: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, raw).ok()?;
    let url = image_url(u.as_str()).ok()?;
    (url.path().starts_with("/gallery/") && is_picture(&url) && url.fragment().is_none())
        .then_some(url)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    if !search && !matches!(args["listingId"].as_str(), None | Some("archive")) {
        return Err("invalid_request");
    }
    let query = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    let year = if search {
        args["filters"]["year"].as_str().unwrap_or("")
    } else {
        ""
    };
    if !year.is_empty() && (year.len() != 4 || !year.parse().is_ok_and(|y| YEARS.contains(&y))) {
        return Err("invalid_request");
    }
    let tree = Node::parse(&http(ARCHIVE)?)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for card in tree.all("div[style*='570px']")? {
        let path = attr(&card, ".gallerylist_img a[href]", "href");
        if !event_path(&path) || (!year.is_empty() && path.get(9..13) != Some(year)) {
            continue;
        }
        let title = text(&card, ".gallery_name_mid b,.gallerylist_name b");
        let note = text(&card, ".gallerylist_name");
        if title.is_empty()
            || (!query.is_empty()
                && !note.to_lowercase().contains(&query)
                && !path.to_lowercase().contains(&query))
            || !seen.insert(path.clone())
        {
            continue;
        }
        let url = asset(&attr(&card, ".gallerylist_img img", "src"));
        let mut row = item(
            &format!("{WORK}{path}"),
            &title,
            url.as_ref().map_or("", Url::as_str),
        );
        row["description"] = json!(note);
        row["url"] = json!(format!("{BASE}{path}"));
        rows.push(row);
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn details(v: &Value) -> Result<Value> {
    let path = site_path(v)?;
    let url = format!("{BASE}{path}");
    let tree = Node::parse(&http(&url)?)?;
    let mut title = text(&tree, ".eventname-g19");
    if title.is_empty() {
        let raw = text(&tree, "title");
        title = raw
            .split_once(": ")
            .map_or(raw.as_str(), |(_, t)| t)
            .to_string();
    }
    if title.is_empty() || title.contains("404 File Not Found") {
        return Err("not_found");
    }
    let cover_url = asset(&attr(&tree, "meta[property='og:image']", "content"));
    let mut m = item(
        &format!("{WORK}{path}"),
        &title,
        cover_url.as_ref().map_or("", Url::as_str),
    );
    m["url"] = json!(url);
    let info = text(&tree, ".infoevent-g19");
    if !info.is_empty() {
        m["description"] = json!(info);
    }
    let author = text(&tree, ".photoby-g19");
    if let Some(name) = author
        .strip_prefix("Photo by ")
        .filter(|name| !name.is_empty())
    {
        m["authors"] = json!([name]);
    }
    Ok(m)
}

fn photos(tree: &Node) -> Result<Vec<Url>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for link in tree.all("a.lightbox[href]")? {
        if let Some(url) = link.attr("href").ok().and_then(|href| asset(&href)) {
            if seen.insert(url.as_str().to_string()) {
                rows.push(url);
            }
        }
    }
    Ok(rows)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let path = site_path(v)?;
    let url = format!("{BASE}{path}");
    let body = http(&url)?;
    let tree = Node::parse(&body)?;
    if text(&tree, "title").contains("404 File Not Found") {
        return Err("not_found");
    }
    let mut numbers = BTreeSet::new();
    // The gallery's desktop selector calls loadpageN, with setN.php visible
    // in its own script. Each public set is one chapter with a complete list.
    if path.ends_with('/') {
        for a in tree.all("a[onclick^='loadpage']")? {
            let call = a.attr("onclick")?;
            let name = call.split_once('(').map_or("", |(name, _)| name.trim());
            if let Some(n) = name
                .strip_prefix("loadpage")
                .and_then(positive)
                .filter(|n| *n <= 32)
            {
                if body.contains(&format!("loadPage('set{n}.php')")) {
                    numbers.insert(n);
                }
            }
        }
    }
    let mut rows = if numbers.is_empty() {
        let count = photos(&tree)?.len();
        if count == 0 {
            return Err("chapter_unavailable");
        }
        vec![C {
            id: format!("{CHAPTER}{path}:0"),
            url,
            title: "ภาพถ่าย".to_string(),
            order: 0,
            count: Some(count),
        }]
    } else {
        numbers
            .into_iter()
            .enumerate()
            .map(|(position, n)| C {
                id: format!("{CHAPTER}{path}:{n}"),
                url: format!("{url}set{n}.php"),
                title: format!("ชุดที่ {n}"),
                order: position,
                count: None,
            })
            .collect()
    };
    sort_chapters(v, &mut rows)?;
    Ok(rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (path, number) = id
        .strip_prefix(CHAPTER)
        .and_then(|id| id.split_once(':'))
        .ok_or("invalid_request")?;
    if !event_path(path) {
        return Err("invalid_request");
    }
    let url = if number == "0" {
        format!("{BASE}{path}")
    } else {
        let n = positive(number)
            .filter(|n| *n <= 32 && path.ends_with('/'))
            .ok_or("invalid_request")?;
        format!("{BASE}{path}set{n}.php")
    };
    let root = Node::parse(&http(&url)?)?;
    Ok(photos(&root)?
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(id, u.path(), i, u.as_str()))
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "propsops.com" | "propsops.net")
}

fn image_request(v: &Value) -> Result<Value> {
    let url = image_url(args_id(v, "url")?)?;
    if !url.path().starts_with("/gallery/") || !is_picture(&url) || url.fragment().is_some() {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
