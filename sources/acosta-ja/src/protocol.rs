const API: &str = "https://acosta.jp/wp-json/wp/v2/gallery";
const WORK: &str = "acosta:work:";
const CHAPTER: &str = "acosta:gallery:";
const UPLOADS: &str = "/wp/wp-content/uploads/";
const AREAS: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("2", "area.hokkaido"),
    ("4", "area.tohoku"),
    ("6", "area.kanto"),
    ("11", "area.chubu"),
    ("16", "area.kinki"),
    ("20", "area.chugoku"),
    ("22", "area.kyushu"),
    ("25", "area.overseas"),
    ("302", "area.limited"),
    ("26", "area.taiwan"),
];

fn listings(r: &[u8]) -> Result<Value> {
    let mut rows = vec![listing(r, "archive", "listing.archive")?];
    // The gallery promotes these region filters; Taiwan remains a direct entry.
    for &(id, key) in &AREAS[1..] {
        rows.push(listing(r, id, key)?);
    }
    Ok(json!({"listings": rows}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let options = AREAS
        .iter()
        .map(|(id, key)| Ok(json!({"value":id,"label":label(r,key)?})))
        .collect::<Result<Vec<_>>>()?;
    Ok(search_filters(vec![
        json!({"type":"select","id":"area","name":label(r,"filter.area")?,"scope":"search","default":"","options":options}),
    ]))
}

fn wp(url: &str) -> Result<Value> {
    serde_json::from_str(&http(url)?).map_err(|_| "parse_error")
}

fn picture(url: &str) -> Option<Url> {
    let u = image_url(url).ok()?;
    (u.fragment().is_none() && u.path().starts_with(UPLOADS) && is_picture(&u)).then_some(u)
}

fn cover_from(row: &Value) -> Option<Url> {
    let media = &row["_embedded"]["wp:featuredmedia"][0];
    media["media_details"]["sizes"]["medium_large"]["source_url"]
        .as_str()
        .and_then(picture)
        .or_else(|| media["source_url"].as_str().and_then(picture))
}

fn gallery_item(row: &Value) -> Option<Value> {
    let id = row["id"].as_u64().filter(|id| *id != 0)?;
    let name = row["title"]["rendered"].as_str()?;
    let name = Node::parse(name).ok()?.text().ok()?;
    if name.is_empty() {
        return None;
    }
    let link = row["link"].as_str()?;
    let validated = Url::parse(link).ok()?;
    if validated.origin().ascii_serialization() != BASE
        || !validated.path().starts_with("/gallery/")
    {
        return None;
    }
    let picture = cover_from(row);
    let mut item = item(
        &format!("{WORK}{id}"),
        &name,
        picture.as_ref().map_or("", Url::as_str),
    );
    item["url"] = json!(link);
    item["status"] = json!("completed");
    Some(item)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let q = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let area = if search {
        port_support::filter(args, "area", AREAS)?
    } else {
        match args["listingId"].as_str() {
            None | Some("archive") => "",
            Some(id) if AREAS[1..].iter().any(|&(area, _)| area == id) => id,
            _ => return Err("invalid_request"),
        }
    };
    let mut url = Url::parse(API).map_err(|_| "internal_error")?;
    // Look ahead by one without depending on optional WP response headers.
    const SCREEN: usize = 12;
    let mut query = url.query_pairs_mut();
    query
        .append_pair("per_page", "13")
        .append_pair("offset", &((page - 1) * SCREEN).to_string())
        .append_pair("orderby", "date")
        .append_pair("order", "desc")
        .append_pair("_embed", "wp:featuredmedia")
        .append_pair("_fields", "id,title,link,area,_links,_embedded");
    if !area.is_empty() {
        query.append_pair("area", area);
    }
    if !q.is_empty() {
        query.append_pair("search", q);
    }
    drop(query);
    let json = wp(url.as_str())?;
    let rows = json.as_array().ok_or("parse_error")?;
    let next = (rows.len() > SCREEN).then_some(page + 1);
    let items = rows.iter().take(SCREEN).filter_map(gallery_item).collect();
    Ok(list_out(items, next))
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn load(id: u64) -> Result<Value> {
    let result = wp(&format!(
        "{API}/{id}?_embed=wp:featuredmedia&_fields=id,title,link,content,_links,_embedded"
    ))?;
    if result["id"].as_u64() != Some(id) || result["content"]["protected"] != false {
        return Err("not_found");
    }
    Ok(result)
}

struct Group {
    title: String,
    images: Vec<Url>,
}

fn gallery_images(node: &Node, selector: &str) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(node
        .all(selector)?
        .into_iter()
        .filter_map(|link| link.attr("href").ok().and_then(|href| picture(&href)))
        .filter(|image| seen.insert(image.path().to_string()))
        .collect())
}

fn groups(row: &Value) -> Result<Vec<Group>> {
    let doc = Node::parse(row["content"]["rendered"].as_str().ok_or("parse_error")?)?;
    let mut groups = Vec::new();
    for section in doc.all("section.gallery-section")? {
        let title = text(&section, ".cameraman-info h3");
        let images = gallery_images(&section, ".gallery-grid .grid-item a[href]")?;
        groups.push(Group { title, images });
    }
    // Older official event reports repeat these IDs for each photographer.
    // Pair names only when the page contains one credit per image section.
    if groups.iter().all(|group| group.images.is_empty()) {
        let galleries = doc.all("[id='photogalleryArea']")?;
        let credits = doc.all("[id='ca']")?;
        let paired = galleries.len() == credits.len();
        groups.clear();
        for (i, section) in galleries.into_iter().enumerate() {
            let title = if paired {
                let credit = text(&credits[i], ".bl__text");
                credit
                    .trim_start_matches("オフィシャルカメラマン")
                    .trim()
                    .to_string()
            } else {
                String::new()
            };
            let images = gallery_images(&section, "a.group[href]")?;
            groups.push(Group { title, images });
        }
    }
    let mut first_keys = BTreeSet::new();
    groups.retain(|g| {
        g.images
            .first()
            .is_some_and(|u| first_keys.insert(u.path().to_string()))
    });
    if groups.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(groups)
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let json = load(id)?;
    let mut item = gallery_item(&json).ok_or("parse_error")?;
    let sets = groups(&json)?;
    let names = sets
        .iter()
        .map(|set| set.title.as_str())
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>();
    if !names.is_empty() {
        item["authors"] = json!(names);
    }
    Ok(item)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work_id(v)?;
    let row = load(id)?;
    let url = row["link"].as_str().ok_or("parse_error")?;
    let mut result = Vec::new();
    for (order, group) in groups(&row)?.into_iter().enumerate() {
        let key = group.images.first().ok_or("parse_error")?.path();
        let title = if group.title.is_empty() {
            format!("写真 {}", order + 1)
        } else {
            group.title
        };
        // Use the first original's provider path as the published group locator.
        // DOM ordinal and lightbox-generated attributes can change.
        result.push(C {
            id: format!("{CHAPTER}{id}:{key}"),
            url: url.to_string(),
            title,
            order,
            count: Some(group.images.len()),
        });
    }
    sort_chapters(v, &mut result)?;
    Ok(result)
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (work, key) = chapter
        .strip_prefix(CHAPTER)
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let id = positive(work).ok_or("invalid_request")?;
    if !key.starts_with(UPLOADS) {
        return Err("invalid_request");
    }
    let selected = groups(&load(id)?)?
        .into_iter()
        .find(|group| group.images.first().is_some_and(|u| u.path() == key))
        .ok_or("not_found")?;
    Ok(selected
        .images
        .into_iter()
        .enumerate()
        .map(|(i, url)| page_value(chapter, url.path(), i, url.as_str()))
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    host == "acosta.jp"
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
