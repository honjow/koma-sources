const ORDER: &[(&str, &str)] = &[("", "filter.site"), ("reverse", "filter.reverse")];
const COLLECTION: &[(&str, &str)] = &[
    ("", "filter.any"),
    ("long", "filter.long"),
    ("short", "filter.short"),
];
const PAGE_SIZE: usize = 9;
const AUTHOR: &str = "随安乐活";

fn allowed_image_host(host: &str) -> bool {
    host == "lehuo.art"
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if u.path().starts_with("/images/") && is_picture(&u) && u.fragment().is_none() {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r, "archive", "listing.archive")?,
        listing(r, "long", "filter.long")?,
        listing(r, "short", "filter.short")?
    ]}))
}

fn choice(r: &[u8], id: &str, options: &[(&str, &str)]) -> Result<Value> {
    let localized: Vec<(&str, String)> = options
        .iter()
        .map(|(v, k)| label(r, k).map(|t| (*v, t)))
        .collect::<Result<_>>()?;
    let options: Vec<_> = localized.iter().map(|(v, t)| (*v, t.as_str())).collect();
    Ok(port_support::select(
        id,
        &label(r, &format!("filter.{id}"))?,
        "search",
        &options,
    ))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(alloc::vec![
        choice(r, "collection", COLLECTION)?,
        choice(r, "order", ORDER)?
    ]))
}

fn work(id: &str) -> Result<(&str, &str)> {
    let (kind, num) = id.split_once('/').ok_or("invalid_request")?;
    if matches!(kind, "comic" | "post")
        && num.len() < 10
        && num.parse::<u32>().is_ok_and(|n| n > 0)
        && num.bytes().all(|b| b.is_ascii_digit())
    {
        Ok((kind, num))
    } else {
        Err("invalid_request")
    }
}

fn display(id: &str, title: &str, raw: &str) -> Value {
    let image = picture(raw);
    let mut v = item(id, title, image.as_ref().map_or("", Url::as_str));
    v["authors"] = json!([AUTHOR]);
    v["url"] = json!(format!("{BASE}/{id}"));
    if id.starts_with("post/") {
        v["status"] = json!("completed");
    }
    v
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let page = pg(v)?;
    let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let tab = if search {
        port_support::filter(args, "collection", COLLECTION)?
    } else {
        match args["listingId"].as_str() {
            None | Some("archive") => "",
            Some(collection @ ("long" | "short")) => collection,
            _ => return Err("invalid_request"),
        }
    };
    let order = if search {
        port_support::filter(args, "order", ORDER)?
    } else {
        ""
    };
    let raw = http(BASE)?;
    let doc = Node::parse(&raw)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for (ty, selector) in [
        ("long", "#long-comics a[href^='/comic/']"),
        ("short", "#short-comics a[href^='/post/']"),
    ] {
        if !tab.is_empty() && tab != ty {
            continue;
        }
        for a in doc.all(selector)? {
            let href = a.attr("href")?;
            let Some(id) = href.strip_prefix('/') else {
                continue;
            };
            if work(id).is_err() || !seen.insert(String::from(id)) {
                continue;
            }
            let Some(img) = a.one("img") else { continue };
            let title = img.attr("alt")?;
            if title.trim().is_empty() || search && !title.to_lowercase().contains(&q) {
                continue;
            }
            rows.push(display(id, title.trim(), &img.attr("src")?));
        }
    }
    if order == "reverse" {
        rows.reverse();
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn get_work(id: &str) -> Result<String> {
    work(id)?;
    http(&format!("{BASE}/{id}"))
}

// Flight serializes its text in JSON string chunks, which can split within an image list.
fn flight(raw: &str) -> String {
    let mut out = String::new();
    for frame in raw.split("self.__next_f.push(").skip(1) {
        let mut stream = serde_json::Deserializer::from_str(frame).into_iter::<Value>();
        if let Some(Ok(v)) = stream.next() {
            if v[0].as_i64() == Some(1) {
                if let Some(text) = v[1].as_str() {
                    out.push_str(text);
                }
            }
        }
    }
    out
}

fn field(raw: &str, prefix: &str) -> Result<Value> {
    let (_, remainder) = raw.split_once(prefix).ok_or("parse_error")?;
    serde_json::Deserializer::from_str(remainder)
        .into_iter::<Value>()
        .next()
        .ok_or("parse_error")?
        .map_err(|_| "parse_error")
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let (kind, _) = work(id)?;
    let doc = get_work(id)?;
    if kind == "post" {
        let comic = field(&flight(&doc), "\"comic\":")?;
        let title = comic["title"].as_str().ok_or("parse_error")?;
        let mut out = display(id, title, comic["coverUrl"].as_str().unwrap_or(""));
        out["description"] = json!(comic["excerpt"].as_str().unwrap_or(""));
        Ok(out)
    } else {
        let root = Node::parse(&doc)?;
        let title = root.require("main h1")?.text()?;
        let image = root
            .require("[class*='ComicInfoPanel_coverFrame'] img")?
            .attr("src")?;
        let mut out = display(id, &title, &image);
        let desc = text(&root, "[class*='ComicInfoPanel_synopsis']");
        let status = text(&root, "[class*='ComicInfoPanel_status']");
        if status.contains("连载中") {
            out["status"] = json!("ongoing");
        } else if status.contains("完结") {
            out["status"] = json!("completed");
        }
        out["description"] = json!(desc.trim_start_matches("作品简介：").trim());
        Ok(out)
    }
}

fn chapter_key(key: &str) -> bool {
    key.len() < 40
        && !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let doc = get_work(id)?;
    let data = flight(&doc);
    if id.starts_with("post/") {
        let comic = field(&data, "\"comic\":")?;
        let pages = comic["images"].as_array().ok_or("parse_error")?;
        let title = comic["title"].as_str().ok_or("parse_error")?;
        return Ok(alloc::vec![C {
            id: id.into(),
            title: title.into(),
            url: format!("{BASE}/{id}"),
            order: 0,
            count: Some(pages.len())
        }]);
    }
    let raw = field(&data, "\"chapters\":")?;
    let rows = raw.as_array().ok_or("parse_error")?;
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    // In Flight the author sends the long-comic chapter list newest first.
    for chapter in rows.iter().rev() {
        let k = chapter["id"]
            .as_str()
            .filter(|x| chapter_key(x))
            .ok_or("parse_error")?;
        let title = chapter["title"].as_str().ok_or("parse_error")?;
        let count = chapter["images"]
            .as_array()
            .map(Vec::len)
            .filter(|n| *n > 0);
        if count.is_none() || !seen.insert(k) {
            continue;
        }
        let chap = format!("{id}/read/{k}");
        result.push(C {
            url: format!("{BASE}/{chap}"),
            id: chap,
            title: title.into(),
            order: result.len(),
            count,
        });
    }
    Ok(result)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    if let Some((manga, key)) = id.split_once("/read/") {
        if work(manga)?.0 != "comic" || !chapter_key(key) {
            return Err("invalid_request");
        }
    } else if work(id)?.0 != "post" {
        return Err("invalid_request");
    }
    let raw = http(&format!("{BASE}/{id}"))?;
    let comic = field(&flight(&raw), "\"comic\":")?;
    let urls = comic["images"].as_array().ok_or("parse_error")?;
    let mut pages = Vec::new();
    for raw in urls {
        let u = picture(raw.as_str().ok_or("parse_error")?)?;
        let index = pages.len();
        pages.push(page_value(id, &index.to_string(), index, u.as_str()));
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
