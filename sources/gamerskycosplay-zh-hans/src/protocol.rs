const SEARCH: &str = "https://so.gamersky.com/all/news";

fn allowed_image_host(host: &str) -> bool {
    matches!(
        host,
        "img1.gamersky.com" | "img2.gamersky.com" | "imgs.gamersky.com" | "image.gamersky.com"
    )
}

fn picture(raw: &str) -> Option<String> {
    let url = port_support::absolute(BASE, raw).ok()?;
    let url = image_url(url.as_str()).ok()?;
    (url.fragment().is_none() && is_picture(&url)).then(|| url.to_string())
}

fn parts(id: &str) -> Result<(&str, &str, &str)> {
    let (section, tail) = id.split_once('/').ok_or("invalid_request")?;
    let (month, number) = tail.split_once('/').ok_or("invalid_request")?;
    if !matches!(section, "news" | "ent")
        || month.len() != 6
        || number.is_empty()
        || number.len() > 12
        || !month
            .bytes()
            .chain(number.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err("invalid_request");
    }
    Ok((section, month, number))
}

fn article_id(raw: &str) -> Option<String> {
    let u = port_support::absolute(BASE, raw).ok()?;
    if u.origin() != Url::parse(BASE).ok()?.origin() {
        return None;
    }
    let id = u.path().strip_prefix('/')?.strip_suffix(".shtml")?;
    parts(id).ok().map(|_| id.to_string())
}

fn url_for(id: &str, page: usize) -> Result<String> {
    parts(id)?;
    if page == 1 {
        Ok(format!("{BASE}/{id}.shtml"))
    } else {
        Ok(format!("{BASE}/{id}_{page}.shtml"))
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"cosplay","listing.cosplay")?,listing(r,"cos","listing.cos")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "tag",
            "filter.gallery",
            &[
                ("", "filter.any"),
                ("cosplay", "listing.cosplay"),
                ("cos", "listing.cos"),
            ],
        )?],
    ))
}

fn cosplay_text(t: &str) -> bool {
    let s = t.to_lowercase();
    s.contains("cos") || s.contains("角色扮演") || s.contains("漫展")
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let query = if search {
        search_term(v)
    } else {
        String::new()
    };
    let p = pg(v)?;
    if !query.is_empty() {
        return search_news(v, &query, p);
    }
    let tag = if search {
        filter_value(v, "tag", &["cosplay", "cos"])?
    } else {
        v["args"]["listingId"].as_str().unwrap_or("cosplay")
    };
    let tag = match tag {
        "" | "cosplay" => 73,
        "cos" => 156,
        _ => return Err("invalid_request"),
    };
    let url = if p == 1 {
        format!("{BASE}/ent/{tag}/")
    } else {
        format!("{BASE}/ent/{tag}/List_{p}.html")
    };
    let root = Node::parse(&http(&url)?)?;
    root.require("ul.pictxt")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for li in root.all("ul.pictxt > li")? {
        let Some(a) = li.one(".tit a[href]") else {
            continue;
        };
        let Some(id) = article_id(&a.attr("href")?) else {
            continue;
        };
        let title = a.text()?;
        let context = text(&li, ".txt");
        let Some(image) = li
            .one(".img img[src]")
            .and_then(|i| i.attr("src").ok())
            .and_then(|s| picture(&s))
        else {
            continue;
        };
        if seen.insert(id.clone()) && cosplay_text(&format!("{title} {context}")) {
            items.push(item(&id, &title, &image));
        }
    }
    let next = format!("List_{}.html", p + 1);
    let has_more = root
        .all("#pe100_page_allnews a[href]")?
        .iter()
        .any(|a| a.attr("href").ok().is_some_and(|s| s == next));
    Ok(list_out(items, has_more.then_some(p + 1)))
}

fn search_news(v: &Value, query: &str, p: usize) -> Result<Value> {
    // The official "News" results have title and excerpt but no covers.
    // Keep previews in the article, avoiding one article request per search hit.
    let tag = filter_value(v, "tag", &["cosplay", "cos"])?;
    let mut url = Url::parse(SEARCH).map_err(|_| "internal_error")?;
    url.query_pairs_mut()
        .append_pair("s", query)
        .append_pair("type", "hot")
        .append_pair("sort", "des")
        .append_pair("post", "0")
        .append_pair("p", &p.to_string());
    let root = Node::parse(&http(url.as_str())?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for li in root.all("ul.search-news-list > li")? {
        let Some(a) = li.one(".t2 a[href]") else {
            continue;
        };
        let Some(id) = article_id(&a.attr("href")?) else {
            continue;
        };
        let title = a.text()?;
        let excerpt = text(&li, ".con");
        let s = format!("{title} {excerpt}").to_lowercase();
        let matches_filter = match tag {
            "cosplay" => cosplay_text(&s),
            "cos" => s.contains("cos"),
            _ => cosplay_text(&s),
        };
        if matches_filter && seen.insert(id.clone()) {
            let mut row = item(&id, &title, "");
            row["description"] = json!(excerpt);
            items.push(row);
        }
    }
    let has_more = root.all(".pagecss a[href]")?.iter().any(|a| {
        let Ok(link) = a.attr("href") else {
            return false;
        };
        url.join(&link).ok().is_some_and(|u| {
            u.origin() == url.origin()
                && u.path() == url.path()
                && u.query_pairs()
                    .any(|(k, x)| k == "p" && x.parse::<usize>() == Ok(p + 1))
        })
    });
    Ok(list_out(items, has_more.then_some(p + 1)))
}

fn photos(root: &Node) -> Result<Vec<String>> {
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    for a in root.all(".Mid2L_con p.GsImageLabel a[href]")? {
        let raw = a.attr("href")?;
        let original = raw
            .split_once("/showimage/id_gamersky.shtml?")
            .and_then(|(_, s)| picture(s));
        let img = a
            .one("img.picact[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s));
        if let Some(u) = original.or(img) {
            if seen.insert(u.clone()) {
                images.push(u);
            }
        }
    }
    Ok(images)
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let url = url_for(id, 1)?;
    let root = Node::parse(&http(&url)?)?;
    let title = text(&root, "h1");
    let images = photos(&root)?;
    if title.trim().is_empty() || images.is_empty() {
        return Err("chapter_unavailable");
    }
    let mut row = item(id, &title, &images[0]);
    row["url"] = json!(url);
    row["description"] = json!(text(&root, ".Mid2L_con p"));
    row["authors"] = json!(["游民星空"]);
    row["tags"] = json!(["Cosplay"]);
    row["status"] = json!("completed");
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let url = url_for(id, 1)?;
    let root = Node::parse(&http(&url)?)?;
    let title = text(&root, "h1");
    let photos = photos(&root)?;
    if title.trim().is_empty() || photos.is_empty() {
        return Err("chapter_unavailable");
    }
    let count = if has_next_article(&root, id, 2)? {
        None
    } else {
        Some(photos.len())
    };
    Ok(vec![C {
        id: id.into(),
        title,
        url,
        order: 0,
        count,
    }])
}

fn has_next_article(root: &Node, id: &str, n: usize) -> Result<bool> {
    let base = Url::parse(&url_for(id, 1)?).map_err(|_| "internal_error")?;
    let next = url_for(id, n)?;
    Ok(root
        .all("#pe100_page_contentpage a[href]")?
        .iter()
        .filter_map(|a| a.attr("href").ok())
        .filter_map(|h| base.join(&h).ok())
        .any(|u| u.as_str() == next))
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for p in 1..=40 {
        let root = Node::parse(&http(&url_for(id, p)?)?)?;
        let images = photos(&root)?;
        if images.is_empty() {
            return Err("chapter_unavailable");
        }
        for (i, u) in images.into_iter().enumerate() {
            if seen.insert(u.clone()) {
                result.push(page_value(
                    id,
                    &format!("{}-{}", p, i + 1),
                    result.len(),
                    &u,
                ));
            }
        }
        if !has_next_article(&root, id, p + 1)? {
            return Ok(result);
        }
    }
    Err("result_too_large")
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u,"headers":image_headers()}))
}
