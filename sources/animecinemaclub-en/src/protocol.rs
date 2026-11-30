const PHOTOGRAPHER: &str = "/photographer";
const AUTHOR: &str = "Christopher Pang";

fn allowed_image_host(host: &str) -> bool {
    host == "www.animecinemaclub.com"
}

fn asset(s: &str) -> Result<Url> {
    let url = port_support::absolute(BASE, s)?;
    let u = image_url(url.as_str())?;
    if !u.path().starts_with("/img/chrispang/")
        || !is_picture(&u)
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u)
}

const WORKS: &[(&str, &str, &str)] = &[
    ("perfect-blue", "Perfect Blue Night", "The screening, studio cosplay portraits and after-party at New People Cinema and Screen Savor."),
    ("selected", "Selected work", "Cosplay portraits, the NorCal Cherry Blossom Festival parade and CarrierCon."),
];

fn work(id: &str) -> Result<(&'static str, &'static str, &'static str)> {
    WORKS.iter().copied().find(|w| w.0 == id).ok_or("not_found")
}

struct Gallery {
    id: String,
    title: String,
    photos: Vec<(String, String)>,
}

fn catalogue() -> Result<Node> {
    Node::parse(&http(&format!("{BASE}{PHOTOGRAPHER}"))?)
}

fn galleries(root: &Node, id: &str) -> Result<Vec<Gallery>> {
    let selector = match work(id)?.0 {
        "perfect-blue" => "#perfect-blue .pb-group button[data-full][data-gallery]",
        _ => "#photos button[data-full][data-gallery]",
    };
    let mut sets: Vec<Gallery> = Vec::new();
    let mut seen = BTreeSet::new();
    for photo in root.all(selector)? {
        let gid = photo.attr("data-gallery")?;
        if !matches!(
            gid.as_str(),
            "pb-screening" | "pb-cosplay" | "pb-after-party" | "selected"
        ) {
            return Err("parse_error");
        }
        let url = asset(&photo.attr("data-full")?)?.to_string();
        if !seen.insert(url.clone()) {
            continue;
        }
        let image = (url, photo.attr("data-alt").unwrap_or_default());
        if let Some(set) = sets.iter_mut().find(|set| set.id == gid) {
            set.photos.push(image);
        } else {
            sets.push(Gallery {
                id: gid,
                title: photo.attr("data-gallery-title")?,
                photos: vec![image],
            });
        }
    }
    if sets.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(sets)
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut event = listing(r, "latest", "listing.latest")?;
    let mut portfolio = listing(r, "archive", "listing.archive")?;
    for row in [&mut event, &mut portfolio] {
        row["supportsPaging"] = json!(false);
    }
    Ok(json!({"listings":[event, portfolio]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "collection",
            "filter.scope",
            &[
                ("", "filter.any"),
                ("perfect-blue", "listing.latest"),
                ("selected", "listing.archive"),
            ],
        )?],
    ))
}

fn work_url(id: &str) -> String {
    let anchor = if id == "perfect-blue" {
        "perfect-blue"
    } else {
        "photos"
    };
    format!("{BASE}{PHOTOGRAPHER}#{anchor}")
}

fn projection(w: (&str, &str, &str), sets: &[Gallery]) -> Value {
    let mut row = item(w.0, w.1, &sets[0].photos[0].0);
    row["url"] = json!(work_url(w.0));
    row["description"] = json!(w.2);
    row["authors"] = json!([AUTHOR]);
    row["tags"] = json!(["Cosplay", "Photography"]);
    row["status"] = json!("completed");
    row
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? > 1 {
        return Ok(list_out(Vec::new(), None));
    }
    let filter = if search {
        filter_value(v, "collection", &["perfect-blue", "selected"])?
    } else {
        match v["args"]["listingId"].as_str() {
            None | Some("latest") => "perfect-blue",
            Some("archive") => "selected",
            _ => return Err("invalid_request"),
        }
    };
    let query = if search {
        search_term(v)
    } else {
        String::new()
    };
    let root = catalogue()?;
    let mut rows = Vec::new();
    for &w in WORKS {
        if !filter.is_empty() && w.0 != filter {
            continue;
        }
        let sets = galleries(&root, w.0)?;
        if w.1.to_lowercase().contains(&query)
            || sets
                .iter()
                .flat_map(|s| &s.photos)
                .any(|p| p.1.to_lowercase().contains(&query))
        {
            rows.push(projection(w, &sets));
        }
    }
    Ok(list_out(rows, None))
}

fn details(v: &Value) -> Result<Value> {
    let w = work(args_id(v, "mangaId")?)?;
    Ok(projection(w, &galleries(&catalogue()?, w.0)?))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let w = work(args_id(v, "mangaId")?)?;
    Ok(galleries(&catalogue()?, w.0)?
        .into_iter()
        .enumerate()
        .map(|(i, set)| C {
            url: if set.id == "selected" {
                work_url(w.0)
            } else {
                format!("{BASE}{PHOTOGRAPHER}#{}", set.id)
            },
            id: set.id,
            title: set.title,
            order: i,
            count: Some(set.photos.len()),
        })
        .collect())
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let work_id = match id {
        "pb-screening" | "pb-cosplay" | "pb-after-party" => "perfect-blue",
        "selected" => "selected",
        _ => return Err("not_found"),
    };
    let set = galleries(&catalogue()?, work_id)?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or("chapter_unavailable")?;
    Ok(set
        .photos
        .iter()
        .enumerate()
        .map(|(i, (url, _))| {
            let key = url.rsplit('/').next().unwrap_or(url);
            page_value(id, key, i, url)
        })
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = asset(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
