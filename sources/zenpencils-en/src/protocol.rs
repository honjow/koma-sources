const WORK: &str = "zp:main";
const AUTHOR: &str = "Gavin Aung Than";
const STATUS: &str = "hiatus";
const TAGS: &[&str] = &["Illustrated quotations", "Short comics"];

fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["url"] = json!(ARCHIVE);
    row["authors"] = json!([AUTHOR]);
    row["status"] = json!(STATUS);
    row["tags"] = json!(TAGS);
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
    } else if args["listingId"].as_str().unwrap_or("catalog") == "catalog" {
        (String::new(), "")
    } else {
        return Err("invalid_request");
    };
    if query.len() > 256 || !["", "hiatus", "completed"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && (status.is_empty() || status == STATUS)
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || AUTHOR.to_lowercase().contains(&query)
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

const ARCHIVE: &str = "https://www.zenpencils.com/archives/";
const COVER: &str = "https://www.zenpencils.com/wp-content/uploads/2012-01-30-1-ralph-waldo-emerson-make-them-cry.gif";
const CHAPTER_PREFIX: &str = "zp-ch:";

fn allowed_image_host(host: &str) -> bool {
    host == "www.zenpencils.com"
}

fn article(id: &str) -> String {
    format!("{BASE}/comic/{id}/")
}

fn allowed_installment(id: &str) -> bool {
    valid_slug(id) && id != "welcome" && !id.ends_with("-explicit")
}

fn explicit_title(title: &str) -> bool {
    title.to_ascii_lowercase().contains("(explicit)")
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    work_id(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let doc = document(ARCHIVE)?;
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    for a in doc.all(".comic-archive-list-wrap .comic-list a[href]")? {
        let title = a.text()?;
        // The publisher uses both periods and colons and identifies explicit entries.
        if title
            .split_once(['.', ':'])
            .and_then(|(n, _)| n.parse::<u16>().ok())
            .is_none()
            || explicit_title(&title)
        {
            continue;
        }
        let Some(url) = a
            .attr("href")
            .ok()
            .and_then(|href| port_support::absolute(BASE, &href).ok())
            .and_then(|u| image_url(u.as_str()).ok())
        else {
            continue;
        };
        let Some(id) = url
            .path()
            .strip_prefix("/comic/")
            .map(|s| s.trim_end_matches('/'))
            .filter(|s| allowed_installment(s))
        else {
            continue;
        };
        if seen.insert(id.to_string()) {
            rows.push(C {
                id: format!("{CHAPTER_PREFIX}{id}"),
                title,
                url: article(id),
                order: rows.len(),
                locked: false,
            });
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn picture(src: &str) -> Option<Url> {
    let absolute = port_support::absolute(BASE, src).ok()?;
    let url = image_url(absolute.as_str()).ok()?;
    let file = url.path().strip_prefix("/wp-content/uploads/")?;
    (url.fragment().is_none()
        && !file.is_empty()
        && file.rsplit_once('.').is_some_and(|(_, ext)| {
            ["jpg", "jpeg", "png", "webp", "gif"]
                .iter()
                .any(|x| ext.eq_ignore_ascii_case(x))
        }))
    .then_some(url)
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let id = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .filter(|s| allowed_installment(s))
        .ok_or("invalid_request")?;
    let doc = document(&article(id))?;
    if explicit_title(&doc.require("title")?.text()?) {
        return Err("chapter_unavailable");
    }
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for img in doc.all("#comic img[src]")? {
        let Some(url) = img.attr("src").ok().and_then(|src| picture(&src)) else {
            continue;
        };
        if seen.insert(url.to_string()) {
            out.push(page_value(chapter, out.len(), url.as_str()));
        }
    }
    Ok(out)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
