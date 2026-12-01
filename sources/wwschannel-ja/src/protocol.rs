const HOST: &str = "www.wws-channel.com";
const CDN: &str = "pub-6e6736ba37d64d4aa5ae63b074884090.r2.dev";
const PAGE_SIZE: usize = 10;
const CHANNELS: &[(&str, u32)] = &[
    ("latest", 0),
    ("music2", 5),
    ("girls2", 3),
    ("fashion2", 2),
    ("gourmet2", 686),
    ("interview2", 4),
    ("town_spot", 12717),
    ("influencer", 20376),
    ("sports", 12737),
    ("cinema", 12795),
    ("miss-con", 12763),
    ("tv", 11270),
    ("radio", 12774),
    ("magazine_book", 12794),
    ("news2", 1),
    ("lifestyle", 11047),
    ("business", 26397),
    ("cosplayer", 14713),
];

fn allowed_image_host(host: &str) -> bool {
    matches!(host, HOST | CDN)
}

fn site_url(raw: &str) -> Result<Url> {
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

fn picture(raw: &str) -> Result<Url> {
    let mut u = port_support::absolute(BASE, raw)?;
    // Older articles use HTTP for the same public WordPress media path.
    if u.scheme() == "http" && matches!(u.host_str(), Some(HOST | CDN)) {
        u.set_scheme("https").map_err(|_| "invalid_request")?;
    }
    let u = image_url(u.as_str())?;
    let valid_path = match u.host_str() {
        Some(HOST) => {
            u.path().starts_with("/wp-content/uploads/") && !u.path().contains("/images/basic-pc/")
        }
        Some(CDN) => true,
        _ => false,
    };
    if !valid_path || !is_picture(&u) || u.fragment().is_some() {
        return Err("invalid_request");
    }
    Ok(u)
}

fn post_path(raw: &str) -> Result<&str> {
    let path = raw.strip_prefix('/').unwrap_or(raw);
    // This archived gallery's lead image and its official thumbnail return 404.
    // Exclude the known incomplete gallery rather than opening a partial reader.
    if path == "cosplayer/118090.html" {
        return Err("not_found");
    }
    let (category, id) = path.split_once('/').ok_or("invalid_request")?;
    let digits = id.strip_suffix(".html").ok_or("invalid_request")?;
    if !category.is_empty()
        && category.len() <= 64
        && category
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && (1..=12).contains(&digits.len())
        && digits.bytes().all(|b| b.is_ascii_digit())
    {
        Ok(path)
    } else {
        Err("invalid_request")
    }
}

fn channel(id: &str) -> Result<u32> {
    CHANNELS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, value)| *value)
        .ok_or("invalid_request")
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut rows = Vec::new();
    for &(id, _) in CHANNELS {
        rows.push(listing(r, id, &format!("listing.{id}"))?);
    }
    Ok(json!({"listings":rows}))
}

fn filters(r: &[u8]) -> Result<Value> {
    if !koma_source_sdk::source_protocol::feature(r, b"source_filter_scope_header_v1") {
        return Ok(json!({"filters":[],"useSearchForFilters":false}));
    }
    let mut names = alloc::vec![label(r, "filter.all")?];
    for &(id, _) in &CHANNELS[1..] {
        names.push(label(r, &format!("listing.{id}"))?);
    }
    let ids = core::iter::once("").chain(CHANNELS[1..].iter().map(|&(id, _)| id));
    let opts: Vec<_> = ids.zip(names.iter().map(String::as_str)).collect();
    Ok(
        json!({"filters":[port_support::select("category",&label(r,"filter.category")?,"search",&opts)],"useSearchForFilters":false}),
    )
}

fn row(u: &Url, title: &str, cover: Option<&Url>) -> Result<Value> {
    let path = post_path(u.path())?;
    let mut result = item(&format!("wws:{path}"), title, cover.map_or("", Url::as_str));
    result["url"] = json!(u.as_str());
    result["status"] = json!("completed");
    Ok(result)
}

fn rest_row(post: &Value) -> Option<Value> {
    let url = site_url(post["link"].as_str()?).ok()?;
    let title = post["title"]["rendered"].as_str()?;
    let title = Node::parse(title).ok()?.text().ok()?;
    if title.is_empty() {
        return None;
    }
    let media = &post["_embedded"]["wp:featuredmedia"][0];
    let cover = media["media_details"]["sizes"]["medium_large"]["source_url"]
        .as_str()
        .and_then(|s| picture(s).ok())
        .or_else(|| media["source_url"].as_str().and_then(|s| picture(s).ok()));
    row(&url, &title, cover.as_ref()).ok()
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let args = &v["args"];
    let q = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let cat = if !search {
        channel(args["listingId"].as_str().unwrap_or("latest"))?
    } else if q.is_empty() {
        0
    } else {
        match args["filters"].get("category") {
            None => 0,
            Some(x) => match x.as_str() {
                Some("") => 0,
                Some(id) => channel(id)?,
                None => return Err("invalid_request"),
            },
        }
    };
    let mut url = site_url("/wp-json/wp/v2/posts")?;
    {
        // One extra upstream record signals continuation without response headers.
        let mut query = url.query_pairs_mut();
        query
            .append_pair("per_page", &(PAGE_SIZE + 1).to_string())
            .append_pair("offset", &((p - 1) * PAGE_SIZE).to_string())
            .append_pair("orderby", if q.is_empty() { "date" } else { "relevance" })
            .append_pair("order", "desc")
            .append_pair("_embed", "wp:featuredmedia")
            .append_pair("_fields", "id,link,title,_links,_embedded");
        if cat != 0 {
            query.append_pair("categories", &cat.to_string());
        }
        if !q.is_empty() {
            query.append_pair("search", q);
        }
    }
    let body = http(url.as_str())?;
    let value: Value = serde_json::from_str(&body).map_err(|_| "parse_error")?;
    let native = value.as_array().ok_or("parse_error")?;
    let items = native.iter().take(PAGE_SIZE).filter_map(rest_row).collect();
    Ok(list_out(items, (native.len() > PAGE_SIZE).then_some(p + 1)))
}

fn home(r: &[u8]) -> Result<Value> {
    let doc = Node::parse(&http(BASE)?)?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all(".pickup .loop > .item")? {
        let Some(t) = card.one(".pickup_info a[href]") else {
            continue;
        };
        let Ok(url) = t.attr("href").and_then(|s| site_url(&s)) else {
            continue;
        };
        let title = t.text()?;
        if title.is_empty() || !seen.insert(url.to_string()) {
            continue;
        }
        let cover = card
            .one(".pickup_image[style]")
            .and_then(|n| n.attr("style").ok())
            .and_then(|s| {
                let tail = s.split_once("url(")?.1.split_once(')')?.0;
                picture(tail.trim().trim_matches(['\'', '"'])).ok()
            });
        if let Ok(item) = row(&url, &title, cover.as_ref()) {
            items.push(item);
        }
    }
    let sections = if items.is_empty() {
        Vec::new()
    } else {
        alloc::vec![json!({
            "id":"pickup","title":label(r,"home.pickup")?,"kind":"mangaList",
            "listingId":"latest","items":items,
        })]
    };
    Ok(json!({"sections":sections}))
}

struct Article {
    url: Url,
    doc: Node,
    title: String,
}

fn article(id: &str, prefix: &str) -> Result<Article> {
    let path = post_path(id.strip_prefix(prefix).ok_or("invalid_request")?)?;
    let url = site_url(&format!("/{path}"))?;
    let mut full = url.clone();
    full.query_pairs_mut().append_pair("view", "more");
    let doc = Node::parse(&http(full.as_str())?)?;
    let title = doc.require(".single_title h2")?.text()?;
    Ok(Article { url, doc, title })
}

fn photos(doc: &Node, selector: &str) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(selector)?
        .iter()
        .filter_map(|n| n.attr("src").ok().and_then(|s| picture(&s).ok()))
        .filter(|u| seen.insert(u.as_str().to_string()))
        .collect())
}

fn lead(doc: &Node) -> Option<Url> {
    doc.one(".single_mainimage img[src]")
        .and_then(|n| n.attr("src").ok())
        .and_then(|s| picture(&s).ok())
        .or_else(|| {
            doc.all("meta[property='og:image']")
                .ok()?
                .iter()
                .filter_map(|n| n.attr("content").ok())
                .find_map(|s| picture(&s).ok())
        })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let a = article(id, "wws:")?;
    let mut result = row(&a.url, &a.title, lead(&a.doc).as_ref())?;
    result["description"] = json!(a
        .doc
        .all("meta[name='description'], meta[property='og:description']")?
        .iter()
        .filter_map(|n| n.attr("content").ok())
        .find(|s| !s.trim().is_empty())
        .unwrap_or_default());
    let tags: Vec<_> = a
        .doc
        .all(".tag .tag_container a")?
        .iter()
        .filter_map(|n| n.text().ok())
        .filter(|s| !s.is_empty())
        .collect();
    result["tags"] = json!(tags);
    Ok(result)
}

fn gallery_link(a: &Article) -> Option<Url> {
    let raw = a
        .doc
        .one(".mini_gallery__more a[href]")?
        .attr("href")
        .ok()?;
    let url = site_url(&raw).ok()?;
    let prefix = format!("{}/attachment/", a.url.path());
    let key = url.path().strip_prefix(&prefix)?;
    if key.is_empty() || key.trim_end_matches('/').contains('/') {
        return None;
    }
    Some(url)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let a = article(id, "wws:")?;
    let path = post_path(a.url.path())?;
    let count = a
        .doc
        .one(".mini_gallery__more a")
        .and_then(|n| n.text().ok())
        .and_then(|s| {
            let n = s.split_once('(')?.1.split_once('枚')?.0;
            n.parse::<usize>().ok().filter(|&n| n > 0)
        });
    if count.is_none() && lead(&a.doc).is_none() {
        return Err("chapter_unavailable");
    }
    Ok(alloc::vec![C {
        id: format!("wwsg:{path}"),
        title: a.title,
        url: a.url.into(),
        order: 0,
        count,
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let a = article(id, "wwsg:")?;
    let images = if let Some(url) = gallery_link(&a) {
        // The short article mini-carousel is randomized and can be limited.
        // The attachment view contains the full editorial order in one request.
        let gallery = Node::parse(&http(url.as_str())?)?;
        let images = photos(
            &gallery,
            ".single.attachment .article ul.slider li img[src]",
        )?;
        if images.is_empty() {
            return Err("parse_error");
        }
        images
    } else {
        let images = photos(
            &a.doc,
            ".single_mainimage img[src], .single_container > .article p img[src]",
        )?;
        if images.is_empty() {
            lead(&a.doc).into_iter().collect()
        } else {
            images
        }
    };
    Ok(images
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"method":"GET","headers":image_headers()}))
}
