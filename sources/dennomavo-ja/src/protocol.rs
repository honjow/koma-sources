fn allowed_image_host(host: &str) -> bool {
    host == "mavo.takekuma.jp"
}

fn text_at(doc: &Node, css: &str) -> Option<String> {
    doc.one(css)?.text().ok().filter(|s| !s.is_empty())
}

fn numeric(s: &str) -> bool {
    !s.is_empty() && s.len() <= 12 && s.bytes().all(|c| c.is_ascii_digit()) && s != "0"
}

fn page_url(path: &str, key: &str, value: &str) -> Result<Url> {
    let mut url = port_support::absolute(BASE, path)?;
    url.query_pairs_mut().append_pair(key, value);
    Ok(url)
}

fn link_id(raw: &str, path: &str, key: &str) -> Option<String> {
    let u = port_support::absolute(BASE, raw).ok()?;
    if u.host_str() != Some("mavo.takekuma.jp") || u.path() != path {
        return None;
    }
    u.query_pairs()
        .find(|(k, v)| k == key && numeric(v))
        .map(|(_, v)| v.into_owned())
}

fn picture(raw: &str) -> Result<Url> {
    let mut u = port_support::absolute(BASE, raw)?;
    if u.scheme() == "http" {
        u.set_scheme("https").map_err(|_| "invalid_request")?;
    }
    let u = image_url(u.as_str())?;
    if u.path().starts_with("/manga/") && u.fragment().is_none() && is_picture(&u) {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn covers(doc: &Node, css: &str) -> Option<Url> {
    picture(&doc.one(css)?.attr("src").ok()?).ok()
}

fn authors(text: &str) -> Vec<&str> {
    text.split('×')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

fn title_rows(doc: &Node, selector: &str) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for anchor in doc.all(selector)? {
        let Some(id) = link_id(&anchor.attr("href")?, "/title.php", "title") else {
            continue;
        };
        let Some(title) = text_at(&anchor, ".mangatitle") else {
            continue;
        };
        if anchor.one("img.caution").is_some()
            || title.starts_with("テスト")
            || !seen.insert(id.clone())
        {
            continue;
        }
        let img = covers(&anchor, "img[src]");
        let mut row = item(&id, &title, img.as_ref().map_or("", Url::as_str));
        row["authors"] = json!(authors(&text_at(&anchor, ".authors").unwrap_or_default()));
        let mut url = page_url("/title.php", "title", &id)?;
        row["url"] = json!(url.as_str());
        if img.is_none() {
            // Invalid nested links in some author bios can break the title
            // card's image scope. Let the host resolve just those covers.
            url.set_fragment(Some("koma-cover"));
            row["cover"] = json!({"kind":"url","url":url.as_str()});
        }
        rows.push(row);
    }
    Ok(rows)
}

fn path_series(path: &str) -> Option<&str> {
    path.strip_prefix("/manga/")?
        .split_once('/')
        .map(|(series, _)| series)
}

fn editorial(home: &Node, titles: &[Value], css: &str) -> Result<Vec<Value>> {
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    // The site ranks episodes, while Koma's listings identify works. A shared,
    // unique manga directory connects the homepage thumbnail to its work in
    // the official title index without a reader request for each episode.
    for link in home.all(css)? {
        let Some(img) = covers(&link, "img[src]") else {
            continue;
        };
        let Some(series) = path_series(img.path()) else {
            continue;
        };
        let mut matches = titles.iter().filter(|row| {
            row["cover"]["url"]
                .as_str()
                .and_then(|s| Url::parse(s).ok())
                .as_ref()
                .and_then(|u| path_series(u.path()))
                == Some(series)
        });
        let Some(row) = matches.next() else { continue };
        if matches.next().is_none() && seen.insert(row["id"].as_str().unwrap_or("")) {
            rows.push(row.clone());
        }
    }
    Ok(rows)
}

fn catalogue() -> Result<Vec<Value>> {
    title_rows(
        &Node::parse(&http("https://mavo.takekuma.jp/all-list.php")?)?,
        "ul.title a[href]",
    )
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut result = Vec::new();
    for id in ["catalogue", "latest", "ranking"] {
        let mut x = listing(r, id, &format!("listing.{id}"))?;
        x["supportsPaging"] = json!(id == "catalogue");
        result.push(x);
    }
    Ok(json!({"listings":result}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn edit_selector(id: &str) -> &'static str {
    if id == "latest" {
        "#title ul.manga > a[href]"
    } else {
        "#w-top10 a[href]"
    }
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let cursor = pg(v)?;
    let rows = if search {
        let query = args["query"].as_str().unwrap_or("").trim();
        if query.is_empty() {
            catalogue()?
        } else {
            let url = page_url("/search.php", "keywords", query)?;
            title_rows(&Node::parse(&http(url.as_str())?)?, "#title .manga a[href]")?
        }
    } else {
        match args["listingId"].as_str().unwrap_or("catalogue") {
            "catalogue" => catalogue()?,
            id @ ("latest" | "ranking") => {
                let index = catalogue()?;
                let home = Node::parse(&http(BASE)?)?;
                editorial(&home, &index, edit_selector(id))?
            }
            _ => return Err("invalid_request"),
        }
    };
    let start = (cursor - 1) * 12;
    let next = (rows.len() > start + 12).then_some(cursor + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(12).collect(),
        next,
    ))
}

fn home(r: &[u8]) -> Result<Value> {
    let titles = catalogue()?;
    let doc = Node::parse(&http(BASE)?)?;
    let mut sections = Vec::new();
    for id in ["latest", "ranking"] {
        let rows = editorial(&doc, &titles, edit_selector(id))?;
        if !rows.is_empty() {
            sections.push(json!({"id":id,"title":label(r,&format!("listing.{id}"))?,"kind":"mangaList","listingId":id,"items":rows}));
        }
    }
    Ok(json!({"sections":sections}))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    if !numeric(id) {
        return Err("invalid_request");
    }
    let url = page_url("/title.php", "title", id)?;
    let doc = Node::parse(&http(url.as_str())?)?;
    let title = text_at(&doc, "#menu strong").ok_or("not_found")?;
    let heading = text_at(&doc, "#menu span.hidden-xs").unwrap_or_default();
    let writer = heading.strip_prefix(&title).unwrap_or("").trim();
    let img = covers(&doc, "h2 > img");
    let mut row = item(id, &title, img.as_ref().map_or("", Url::as_str));
    row["url"] = json!(url.as_str());
    row["authors"] = json!(authors(writer));
    if let Some(desc) = text_at(&doc, "#description, div.description") {
        row["description"] = json!(desc);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let book = args_id(v, "mangaId")?;
    if !numeric(book) {
        return Err("invalid_request");
    }
    let doc = Node::parse(&http(page_url("/title.php", "title", book)?.as_str())?)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for link in doc.all("#title ul.manga > a[href]")?.into_iter().rev() {
        let Some(id) = link_id(&link.attr("href")?, "/viewer.php", "id") else {
            continue;
        };
        let Some(title) = text_at(&link, ".mangatitle") else {
            continue;
        };
        if link.one("img.caution").is_some() || !seen.insert(id.clone()) {
            continue;
        }
        rows.push(C {
            title,
            url: page_url("/viewer.php", "id", &id)?.to_string(),
            id,
            order: rows.len(),
            count: None,
        });
    }
    Ok(rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    if !numeric(id) {
        return Err("invalid_request");
    }
    let doc = Node::parse(&http(page_url("/viewer.php", "id", id)?.as_str())?)?;
    if doc.one("#menu img.caution, .manga-caution").is_some() {
        return Err("chapter_unavailable");
    }
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();
    for node in doc.all("div.page img.img-responsive")? {
        let lazy = node.attr("data-original").unwrap_or_default();
        let raw = if lazy.is_empty() {
            node.attr("src")?
        } else {
            lazy
        };
        let u = picture(&raw)?;
        if seen.insert(u.to_string()) {
            let index = pages.len();
            pages.push(page_value(id, &index.to_string(), index, u.as_str()));
        }
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let raw = args_id(v, "url")?;
    let image = if raw.ends_with("#koma-cover") {
        let id = link_id(raw, "/title.php", "title").ok_or("invalid_request")?;
        let url = page_url("/title.php", "title", &id)?;
        let doc = Node::parse(&http(url.as_str())?)?;
        covers(&doc, "#logo h2 > img").ok_or("not_found")?
    } else {
        picture(raw)?
    };
    Ok(json!({"url":image.as_str(),"headers":image_headers()}))
}
