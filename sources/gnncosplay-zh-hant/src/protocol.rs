const WORK: &str = "gnncosplay:gallery:";
const CHAPTER: &str = "gnncosplay:album:";
const PHOTO: &str = ".GN-lbox3B img[name='gnnPIC'][src]";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[listing(r,"latest","listing.latest")?,listing(r,"frontier","listing.frontier")?]}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "scope",
            "filter.order",
            &[("", "filter.default"), ("frontier", "filter.alt")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "p2.bahamut.com.tw"
}

fn photo(raw: &str) -> Option<Url> {
    let mut u = image_url(raw).ok()?;
    if !is_picture(&u) || !u.path().starts_with("/B/") || u.fragment().is_some() {
        return None;
    }
    u.set_query(None);
    Some(u)
}

fn gallery_title(title: &str) -> bool {
    title.to_ascii_lowercase().contains("cosplay")
        && (title.contains("照片集錦") || title.contains("照片大集錦"))
}

fn key(s: &str) -> Option<&str> {
    let n = s.parse::<u64>().ok()?;
    (n > 0 && n.to_string() == s).then_some(s)
}

fn id_from_link(base: &Url, href: &str) -> Option<String> {
    let u = base.join(href).ok()?;
    if u.scheme() != "https"
        || u.host_str() != Some("gnn.gamer.com.tw")
        || u.path() != "/detail.php"
    {
        return None;
    }
    u.query_pairs()
        .find(|(name, _)| name == "sn")
        .and_then(|(_, value)| key(&value).map(String::from))
}

fn article(id: &str) -> String {
    format!("{BASE}/detail.php?sn={id}")
}

fn work(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(key)
        .ok_or("invalid_request")
}

fn row(id: &str, title: &str, cover: &Url, summary: &str) -> Value {
    let mut v = item(&format!("{WORK}{id}"), title, cover.as_str());
    v["url"] = json!(article(id));
    v["authors"] = json!(["巴哈姆特 GNN"]);
    v["description"] = json!(summary);
    v["status"] = json!("completed");
    v["tags"] = json!(["Cosplay", "展場攝影"]);
    v
}

fn tag_page(tag: &str, p: usize) -> Result<(Node, Url)> {
    let mut u = Url::parse(&format!("{BASE}/search_tag.php")).map_err(|_| "internal_error")?;
    u.query_pairs_mut()
        .append_pair("q", tag)
        .append_pair("page", &p.to_string());
    Ok((Node::parse(&http(u.as_str())?)?, u))
}

fn next_tag_page(doc: &Node, url: &Url, p: usize) -> Result<bool> {
    let n = (p + 1).to_string();
    for a in doc.all("a[href^='search_tag.php?page=']")? {
        if let Ok(u) = url.join(&a.attr("href")?) {
            if u.query_pairs().any(|(k, v)| k == "page" && v == n) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let frontier = if search {
        filter_value(v, "scope", &["frontier"])? == "frontier"
    } else {
        v["args"]["listingId"] == "frontier"
    };
    let tag = if frontier {
        "開拓動漫祭"
    } else {
        "cosplay"
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let start = pg(v)?;
    // The upstream tag contains news as well as albums. Follow its next
    // link across a bounded sparse window and never emit an empty next page.
    for p in start..start + 3 {
        let (doc, url) = tag_page(tag, p)?;
        let next = next_tag_page(&doc, &url, p)?.then_some(p + 1);
        let mut rows = Vec::new();
        let mut seen = BTreeSet::new();
        for card in doc.all(".GN-lbox2B")? {
            let title = text(&card, ".GN-lbox2D a");
            if !gallery_title(&title) || !title.to_lowercase().contains(&q) {
                continue;
            }
            let href = attr(&card, ".GN-lbox2D a", "href");
            let Some(id) = id_from_link(&url, &href) else {
                continue;
            };
            let cover = attr(&card, ".GN-lbox2E img[src]", "src");
            let Some(cover) = photo(&cover) else { continue };
            if seen.insert(id.clone()) {
                rows.push(row(&id, &title, &cover, &text(&card, ".GN-lbox2C")));
            }
        }
        if !rows.is_empty() || next.is_none() {
            return Ok(list_out(rows, next));
        }
    }
    Ok(list_out(Vec::new(), None))
}

fn load(id: &str) -> Result<(String, Node)> {
    let doc = Node::parse(&http(&article(id))?)?;
    let title = text(&doc, ".GN-lbox3 h1");
    if !gallery_title(&title) {
        return Err("not_found");
    }
    Ok((title, doc))
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(PHOTO)?
        .into_iter()
        .filter_map(|n| photo(&n.attr("src").ok()?))
        .filter(|u| seen.insert(u.to_string()))
        .collect())
}

fn details(v: &Value) -> Result<Value> {
    let id = work(v)?;
    let (title, doc) = load(id)?;
    let cover = photo(&attr(&doc, "meta[property='og:image']", "content"))
        .or_else(|| photo(&attr(&doc, PHOTO, "src")))
        .ok_or("chapter_unavailable")?;
    let desc = attr(&doc, "meta[property='og:description']", "content");
    Ok(row(id, &title, &cover, &desc))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work(v)?;
    let (title, doc) = load(id)?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{id}"),
        title,
        url: article(id),
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix(CHAPTER)
        .and_then(key)
        .ok_or("invalid_request")?;
    let (_, doc) = load(id)?;
    Ok(photos(&doc)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = photo(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
