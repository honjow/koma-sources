fn slug(value: &str) -> Result<&str> {
    if (1..=120).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        Ok(value)
    } else {
        Err("invalid_request")
    }
}

fn site_slug<'a>(url: &'a Url, prefix: &str) -> Result<&'a str> {
    if url.host_str() != Some("to-ti.in") || url.scheme() != "https" {
        return Err("invalid_request");
    }
    slug(
        url.path()
            .strip_prefix(prefix)
            .ok_or("invalid_request")?
            .trim_end_matches('/'),
    )
}

fn allowed_image_host(host: &str) -> bool {
    host == "to-ti.in"
}

fn picture(value: &str) -> Result<Url> {
    let value = if let Some(tail) = value.strip_prefix("http://to-ti.in/") {
        format!("{BASE}/{tail}")
    } else {
        value.to_string()
    };
    let url = image_url(port_support::absolute(BASE, &value)?.as_str())?;
    if url.fragment().is_some()
        || !url.path().starts_with("/wp-content/uploads/")
        || !is_picture(&url)
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn label_text(node: &Node, selector: &str) -> String {
    node.one(selector)
        .and_then(|matched| matched.text().ok())
        .unwrap_or_default()
}

fn title_text(value: &str) -> &str {
    value
        .strip_prefix('「')
        .and_then(|t| t.strip_suffix('」'))
        .unwrap_or(value)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "archive", "listing.archive")?]}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let query = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let address = if !query.is_empty() {
        if page > 1 {
            return Ok(list_out(Vec::new(), None));
        }
        if query.len() > 256 {
            return Err("invalid_request");
        }
        let mut url = Url::parse(BASE).map_err(|_| "internal_error")?;
        url.query_pairs_mut()
            .append_pair("post_type", "product")
            .append_pair("s", query);
        url.to_string()
    } else if page == 1 {
        format!("{BASE}/product")
    } else {
        // The current theme serves ten cards per screen. The first AJAX page
        // is identical to /product, so the second screen requests _page=2.
        format!("{BASE}/product_paging?_page={page}")
    };
    let doc = Node::parse(&http(&address)?)?;
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    for row in doc.all("article")? {
        let Some(a) = row.one("a[href*='/product/']") else {
            continue;
        };
        let url = port_support::absolute(BASE, &a.attr("href")?)?;
        let Ok(id) = site_slug(&url, "/product/") else {
            continue;
        };
        if matches!(id, "store_information" | "encounto-ti") || !seen.insert(id.to_string()) {
            continue;
        }
        let title = label_text(&row, "h3");
        if title.is_empty() {
            continue;
        }
        let cover = row
            .one("p.image img[src]")
            .and_then(|n| n.attr("src").ok())
            .and_then(|s| picture(&s).ok());
        let mut manga = item(
            &format!("torch:{id}"),
            title_text(&title),
            cover.as_ref().map_or("", Url::as_str),
        );
        manga["url"] = json!(url.as_str());
        items.push(manga);
    }
    Ok(list_out(items, query.is_empty().then_some(page + 1)))
}

fn manga_id(id: &str) -> Result<&str> {
    slug(id.strip_prefix("torch:").ok_or("invalid_request")?)
}

fn details(v: &Value) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let url = format!("{BASE}/product/{}", manga_id(mid)?);
    let doc = Node::parse(&http(&url)?)?;
    let work = doc.require(".work_detail")?;
    let title = label_text(&work, "header h3");
    if title.is_empty() {
        return Err("not_found");
    }
    let cover = work
        .one("header p.cover img[src]")
        .and_then(|n| n.attr("src").ok())
        .and_then(|s| picture(&s).ok());
    let mut out = item(
        mid,
        title_text(&title),
        cover.as_ref().map_or("", Url::as_str),
    );
    let author = label_text(&doc, ".profile p.name");
    if !author.is_empty() {
        out["authors"] = json!([author]);
    }
    out["description"] = json!(label_text(&work, ".description"));
    out["url"] = json!(url);
    Ok(out)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = manga_id(args_id(v, "mangaId")?)?;
    let doc = Node::parse(&http(&format!("{BASE}/product/{id}"))?)?;
    let work = doc.require(".work_detail")?;
    let mut links = work.all(".episode ul li a[href*='/story/']")?;
    if links.is_empty() {
        if let Some(a) = work.one("header p.cover a[href*='/story/']") {
            links.push(a);
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for a in links {
        let url = port_support::absolute(BASE, &a.attr("href")?)?;
        let ep = site_slug(&url, "/story/")?;
        if !seen.insert(ep.to_string()) {
            continue;
        }
        let title = label_text(&a, "span");
        out.push(C {
            id: format!("torch-story:{ep}"),
            title: if title.is_empty() {
                label_text(&work, "header h3")
            } else {
                title
            },
            url: url.to_string(),
            order: out.len(),
            count: None,
        });
    }
    Ok(out)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let ep = slug(id.strip_prefix("torch-story:").ok_or("invalid_request")?)?;
    let doc = Node::parse(&http(&format!("{BASE}/story/{ep}"))?)?;
    let mut pages = Vec::new();
    for node in doc.all(".manga_page:not(.info_page) span[img-url]")? {
        let img = picture(&node.attr("img-url")?)?;
        if img
            .path()
            .rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with("AD"))
        {
            continue;
        }
        let n = pages.len();
        pages.push(page_value(id, &n.to_string(), n, img.as_str()));
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
