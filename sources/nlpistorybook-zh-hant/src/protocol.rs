const PAGE_SIZE: usize = 8;

fn allowed_image_host(host: &str) -> bool {
    host == "storybook.nlpi.edu.tw"
}

fn asset(raw: &str, prefix: &str) -> Option<String> {
    let url = port_support::absolute(BASE, raw).ok()?;
    if !url.path().starts_with(prefix)
        || url.query().is_some()
        || url.fragment().is_some()
        || !is_picture(&url)
    {
        return None;
    }
    image_url(url.as_str()).ok().map(|url| url.to_string())
}

// Validated editions of the public library shelves. Koma's URL-image route
// cannot combine the site's Chinese text PNG with its separate illustration.
// Keep titles with complete Chinese page images and verify that on every read.
fn edition_date(id: &str) -> Option<u32> {
    match id {
        "261" => Some(20141001),
        "117" => Some(20131122),
        "1426" | "1427" | "1428" | "1430" | "1431" | "1433" | "1434" | "1436" | "1438" => {
            Some(20230322)
        }
        _ => None,
    }
}

fn book_no(id: &str) -> Result<&str> {
    edition_date(id).map(|_| id).ok_or("not_found")
}

fn detail_url(id: &str) -> Result<String> {
    Ok(format!("{BASE}/book-single.aspx?BookNO={}", book_no(id)?))
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r, "popular", "filter.sel")?, listing(r, "latest", "filter.new")?, listing(r, "archive", "listing.archive")?, listing(r, "stars", "filter.stars")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(vec![localized_filter(
        r,
        "shelf",
        "filter.shelf",
        &[
            ("", "filter.all"),
            ("sel", "filter.sel"),
            ("stars", "filter.stars"),
            ("new", "filter.new"),
        ],
    )?]))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let shelf = if search {
        filter_value(v, "shelf", &["sel", "stars", "new"])?
    } else {
        match v["args"]["listingId"].as_str() {
            None | Some("popular") => "sel",
            Some("latest") => "new",
            Some("archive") => "",
            Some("stars") => "stars",
            _ => return Err("invalid_request"),
        }
    };
    let selector = match shelf {
        "stars" => "#content-five .card",
        "sel" => "#content-one .card",
        _ => ".tab-content .card",
    };
    let query = if search {
        search_term(v)
    } else {
        String::new()
    };
    let root = Node::parse(&http(&format!("{BASE}/"))?)?;
    let cards = root.all(selector)?;
    if cards.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for card in cards {
        let Some(title_link) = card.one("a.card-title[href]") else {
            continue;
        };
        let link = title_link.attr("href")?;
        let Some(id) = link.strip_prefix("book-single.aspx?BookNO=") else {
            continue;
        };
        let title = title_link.text()?.trim().to_string();
        if book_no(id).is_err() || title.is_empty() || !title.to_lowercase().contains(&query) {
            continue;
        }
        let Some(url) = card
            .one("img[src^='upload/cover/']")
            .and_then(|img| img.attr("src").ok())
            .and_then(|src| asset(&src, "/upload/cover/"))
        else {
            continue;
        };
        if seen.insert(id.to_string()) {
            let mut row = item(id, &title, &url);
            row["status"] = json!("completed");
            rows.push(row);
        }
    }
    if shelf == "new" {
        rows.sort_by_key(|row| core::cmp::Reverse(row["id"].as_str().and_then(edition_date)));
    }
    browse_page(v, rows, PAGE_SIZE)
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let page = detail_url(id)?;
    let root = Node::parse(&http(&page)?)?;
    let title = text(&root, "form#form1 .card-title");
    if title.is_empty() {
        return Err("not_found");
    }
    let image = root
        .require("form#form1 img[src^='upload/cover/']")?
        .attr("src")?;
    let image = asset(&image, "/upload/cover/").ok_or("parse_error")?;
    let mut out = item(id, &title, &image);
    out["url"] = json!(page);
    out["status"] = json!("completed");
    out["description"] = json!(text(&root, ".book-summary"));
    let mut tags = Vec::new();
    for row in root.all("form#form1 .work-des")? {
        let cells = row.all("span")?;
        if cells.len() < 3 {
            continue;
        }
        let key = cells[0].text()?;
        if key.trim() == "作者" {
            let name = cells[2].text()?;
            if !name.trim().is_empty() {
                out["authors"] = json!([name.trim()]);
            }
        }
        if matches!(key.trim(), "主題" | "適讀年齡") {
            for a in cells[2].all("a")? {
                let t = a.text()?.trim().to_string();
                if !t.is_empty() {
                    tags.push(t);
                }
            }
        }
    }
    out["tags"] = json!(tags);
    Ok(out)
}

fn book_manifest(id: &str) -> Result<(String, Vec<String>)> {
    let id = book_no(id)?;
    let viewer = format!("{BASE}/playbook2.aspx?NO={id}");
    // The official viewer loads this public manifest. Read it directly to
    // keep adjacent book prefetch to one lightweight request.
    let data: Value = serde_json::from_str(&http(&format!("{BASE}/json/{id}.json"))?)
        .map_err(|_| "parse_error")?;
    let prefix = format!("/upload/content/{id}/");
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();
    for row in data["pages"].as_array().ok_or("parse_error")? {
        let path = row["img"].as_str().unwrap_or_default();
        // The official spread layout inserts slots without a page image.
        if ["text_ch", "text_py", "text_en"]
            .iter()
            .any(|key| row[*key].as_str().is_some_and(|s| !s.is_empty()))
        {
            return Err("chapter_unavailable");
        }
        if !path.is_empty() {
            let url = asset(path, &prefix).ok_or("parse_error")?;
            if !seen.insert(url.clone()) {
                return Err("parse_error");
            }
            pages.push(url);
        }
    }
    if pages.len() < 2 {
        return Err("chapter_unavailable");
    }
    Ok((viewer, pages))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let (url, pages) = book_manifest(id)?;
    Ok(vec![C {
        id: id.to_string(),
        title: "閱讀繪本".into(),
        url,
        order: 0,
        count: Some(pages.len()),
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (_, images) = book_manifest(id)?;
    Ok(images
        .iter()
        .enumerate()
        .map(|(i, url)| page_value(id, &(i + 1).to_string(), i, url))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = args_id(v, "url")?;
    let url = asset(url, "/upload/cover/")
        .or_else(|| asset(url, "/upload/content/"))
        .ok_or("invalid_request")?;
    Ok(json!({"url":url,"headers":image_headers()}))
}
