const COLLECTION: &[(&str, &str)] = &[("", "Cosplay"), ("contest", "Cosplay大賽")];
const SITE_API: &str = "https://www.4gamers.com.tw/site/api";

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "img.4gamers.com.tw" | "thumbor.4gamers.com.tw")
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(s)?;
    let format_ok = match u.host_str() {
        Some("img.4gamers.com.tw") => is_picture(&u),
        Some("thumbor.4gamers.com.tw") => u.path().contains("format(jpeg)"),
        _ => false,
    };
    if format_ok && u.fragment().is_none() {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({
        "listings": [
            listing(r, "latest", "listing.latest")?,
            listing(r, "contest", "filter.contest")?
        ]
    }))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.any")?;
    let contest = label(r, "filter.contest")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "collection",
            &label(r, "filter.collection")?,
            "search",
            &[("", &all), ("contest", &contest)]
        )],
    ))
}

fn payload(s: &str) -> Result<Value> {
    let mut json: Value = serde_json::from_str(s).map_err(|_| "parse_error")?;
    json.as_object_mut()
        .and_then(|v| v.remove("data"))
        .ok_or("parse_error")
}

fn tag_available(raw: &Value, tag: &str) -> bool {
    raw["tags"].as_array().is_some_and(|tags| {
        tags.iter()
            .any(|t| t.as_str().is_some_and(|s| s.eq_ignore_ascii_case(tag)))
    })
}

fn display(row: &Value) -> Option<Value> {
    let id = row["id"].as_u64().filter(|x| *x > 0)?.to_string();
    let title = row["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let thumbnail = row["smallBannerUrl"].as_str().and_then(|s| picture(s).ok());
    let mut v = item(&id, title, thumbnail.as_ref().map_or("", Url::as_str));
    if let Some(author) = row["author"]["nickname"].as_str() {
        v["authors"] = json!([author]);
    }
    if let Some(tags) = row["tags"].as_array() {
        v["tags"] = json!(tags);
    }
    v["url"] = json!(row["canonicalUrl"].as_str().unwrap_or(""));
    v["status"] = json!("completed");
    v["contentRating"] = json!(if row["adultContent"] == true
        || row["category"]["adultContent"] == true
        || tag_available(row, "18禁")
    {
        "explicit"
    } else {
        "suggestive"
    });
    Some(v)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let selection = if search {
        port_support::filter(args, "collection", COLLECTION)?
    } else {
        match args["listingId"].as_str() {
            None | Some("" | "latest") => "",
            Some("contest") => "contest",
            Some(_) => return Err("invalid_request"),
        }
    };
    let tag = if selection == "contest" {
        "Cosplay大賽"
    } else {
        "Cosplay"
    };
    let q = args["query"].as_str().unwrap_or("").trim();
    let mut shown = BTreeSet::new();
    if search && !q.is_empty() {
        if page != 1 {
            return Ok(list_out(Vec::new(), None));
        }
        // The site's search admits a bounded result set and does not publish a search cursor.
        let body = json!({"term":q,"pageSize":20}).to_string();
        let body = port_support::request(
            &format!("{SITE_API}/news/search"),
            "POST",
            json!({"Accept":"application/json","Content-Type":"application/json","Referer":format!("{BASE}/search"),"User-Agent":CLIENT}),
            Some(&body),
        )?;
        let data = payload(&body)?;
        let rows = data.as_array().ok_or("parse_error")?;
        let items = rows
            .iter()
            .filter(|row| tag_available(row, tag))
            .filter_map(display)
            .filter(|row| {
                row["id"]
                    .as_str()
                    .is_some_and(|id| shown.insert(String::from(id)))
            })
            .collect();
        return Ok(list_out(items, None));
    }
    let mut u = Url::parse(&format!("{SITE_API}/news/by-tag")).map_err(|_| "internal_error")?;
    u.query_pairs_mut()
        .append_pair("tag", tag)
        .append_pair("nextStart", &((page - 1) * 12).to_string())
        .append_pair("pageSize", "12");
    let data = payload(&http(u.as_str())?)?;
    let rows = data["results"].as_array().ok_or("parse_error")?;
    let items = rows
        .iter()
        .filter_map(display)
        .filter(|row| {
            row["id"]
                .as_str()
                .is_some_and(|id| shown.insert(String::from(id)))
        })
        .collect();
    let next = data["pager"]["nextPageNumber"]
        .as_u64()
        .filter(|n| *n == page as u64 + 1)
        .map(|_| page + 1);
    Ok(list_out(items, next))
}

fn article(id: &str) -> Result<Value> {
    if id.len() > 10
        || !id.bytes().all(|b| b.is_ascii_digit())
        || !id.parse::<u64>().is_ok_and(|n| n > 0)
    {
        return Err("invalid_request");
    }
    let d = payload(&http(&format!("{SITE_API}/news/find-section?sub={id}"))?)?;
    if d.is_null() || !(tag_available(&d, "Cosplay") || tag_available(&d, "Cosplay大賽")) {
        return Err("not_found");
    }
    if d["status"] != "PUBLISHED" {
        return Err("chapter_unavailable");
    }
    Ok(d)
}

fn add_image(raw: Option<&str>, seen: &mut BTreeSet<Url>, images: &mut Vec<Url>) {
    if let Some(u) = raw.and_then(|s| picture(s).ok()) {
        if seen.insert(u.clone()) {
            images.push(u);
        }
    }
}

fn images(d: &Value) -> Result<Vec<Url>> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let sections = d["contentSection"]["sections"]
        .as_array()
        .ok_or("parse_error")?;
    for section in sections {
        match section["@type"].as_str() {
            Some("ImageGroupSection") => {
                if let Some(a) = section["items"].as_array() {
                    for image in a {
                        add_image(image["url"].as_str(), &mut seen, &mut out);
                    }
                }
            }
            Some("RawHtmlSection") => {
                let html = section["html"].as_str().ok_or("parse_error")?;
                let dom = Node::parse(html)?;
                for img in dom.all("img[src]")? {
                    let source = img.attr("src")?;
                    add_image(Some(&source), &mut seen, &mut out);
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        Err("chapter_unavailable")
    } else {
        Ok(out)
    }
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let d = article(id)?;
    let mut result = display(&d).ok_or("parse_error")?;
    result["description"] = json!(d["intro"].as_str().unwrap_or(""));
    Ok(result)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let d = article(id)?;
    let title = d["title"].as_str().ok_or("parse_error")?;
    let url = d["canonicalUrl"].as_str().ok_or("parse_error")?;
    Ok(alloc::vec![C {
        id: format!("article:{id}"),
        title: title.trim().into(),
        url: url.into(),
        order: 0,
        count: Some(images(&d)?.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let key = id.strip_prefix("article:").ok_or("invalid_request")?;
    Ok(images(&article(key)?)?
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
