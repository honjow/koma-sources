const HOST: &str = "cucumber.gigidigi.com";
const ARCHIVE: &str = "https://cucumber.gigidigi.com/129-2/";
const COVER: &str = "https://cucumber.gigidigi.com/wp-content/uploads/2012/07/coverfinal.jpg";
const WORK: &str = "cq:main";
const CHAPTER_PREFIX: &str = "cq-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == HOST
}

fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["url"] = json!(ARCHIVE);
    row["authors"] = json!(["Gigi D.G."]);
    row["status"] = json!("hiatus");
    row["tags"] = json!(["Fantasy", "Adventure"]);
    row["description"] = json!(DESCRIPTION);
    row
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"status","type":"select","scope":"search",
        "name":label(r,"filter.status")?,"default":"",
        "options":[{"value":"","label":label(r,"filter.all")?},
            {"value":"hiatus","label":label(r,"status.hiatus")?},
            {"value":"completed","label":label(r,"status.completed")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        result["useSearchForFilters"] = json!(true);
    }
    Ok(result)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let (query, status) = if search {
        (
            args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            args["filters"]["status"].as_str().unwrap_or(""),
        )
    } else {
        (String::new(), "")
    };
    if query.len() > 256 || !["", "hiatus", "completed"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && status != "completed"
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || DESCRIPTION.to_lowercase().contains(&query));
    Ok(list_out(if matches { vec![work()] } else { vec![] }, None))
}

fn work_id(v: &Value) -> Result<()> {
    if args_id(v, "mangaId")? == WORK {
        Ok(())
    } else {
        Err("invalid_request")
    }
}

fn details(v: &Value) -> Result<Value> {
    work_id(v)?;
    Ok(work())
}

fn page_key(path: &str) -> Option<&str> {
    let id = path.strip_prefix("/cq/")?.trim_end_matches('/');
    valid_slug(id).then_some(id)
}

fn edition_url(id: &str) -> String {
    format!("{BASE}/cq/{id}/")
}

struct Section {
    title: String,
    pages: Vec<String>,
}

fn archive() -> Result<Vec<Section>> {
    let doc = document(ARCHIVE)?;
    let mut sections = vec![];
    let mut seen = BTreeSet::new();
    for group in doc.all("article .post-content p")? {
        let mut pages = vec![];
        for a in group.all("a[href]")? {
            let Ok(href) = a.attr("href") else { continue };
            let Ok(u) = port_support::absolute(ARCHIVE, &href) else {
                continue;
            };
            if u.host_str() != Some(HOST) {
                continue;
            }
            let Some(id) = page_key(u.path()) else {
                continue;
            };
            if seen.insert(id.to_string()) {
                pages.push(id.to_string());
            }
        }
        if pages.is_empty() {
            continue;
        }
        let heading = opt_text(&group, "strong");
        let title = if heading.is_empty() {
            // Two archived interludes are plain paragraph text rather than <strong>.
            let text = group.text()?;
            let mut words = text.split_whitespace();
            let kind = words.next().ok_or("parse_error")?;
            let number = words.next().ok_or("parse_error")?;
            if kind != "Interlude" || !number.bytes().all(|b| b.is_ascii_digit()) {
                return Err("parse_error");
            }
            format!("{kind} {number}")
        } else {
            heading.trim_end_matches('|').trim().to_string()
        };
        sections.push(Section { title, pages });
    }
    if sections.is_empty() {
        return Err("parse_error");
    }
    Ok(sections)
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? != 1 {
        return Ok((vec![], None));
    }
    let mut out: Vec<_> = archive()?
        .into_iter()
        .enumerate()
        .map(|(order, s)| C {
            id: format!("{CHAPTER_PREFIX}{}", s.pages[0]),
            title: s.title,
            url: edition_url(&s.pages[0]),
            order,
            locked: false,
        })
        .collect();
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => out.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((out, None))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let key = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let section = archive()?
        .into_iter()
        .find(|s| s.pages[0] == key)
        .ok_or("not_found")?;
    // Return the official page order in one archive request. Resolve only the page the host needs.
    Ok(section
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| page_value(chapter, i, &format!("{}#koma-page", edition_url(p))))
        .collect())
}

fn is_picture(u: &Url) -> bool {
    u.fragment().is_none()
        && (u.path().starts_with("/wp-content/uploads/")
            || u.path().starts_with("/wp-content/webcomic/cq/"))
        && u.path().rsplit('.').next().is_some_and(|ext| {
            ["jpg", "jpeg", "png", "webp", "gif"]
                .iter()
                .any(|e| ext.eq_ignore_ascii_case(e))
        })
}

fn image_request(v: &Value) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    if u.fragment() == Some("koma-page") && u.query().is_none() && page_key(u.path()).is_some() {
        u.set_fragment(None);
        let doc = document(u.as_str())?;
        let src = doc.require(".webcomic-image img[src]")?.attr("src")?;
        u = image_url(port_support::absolute(u.as_str(), &src)?.as_str())?;
    }
    if !is_picture(&u) {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
