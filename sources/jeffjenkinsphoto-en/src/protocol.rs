const PORTFOLIO: &str = "https://www.jeffjenkinsphotography.com/#/portfolio";
const PAGE_SIZE: usize = 8;
const CATEGORIES: &[(&str, &str)] = &[
    ("", "filter.any"),
    ("gaming", "filter.gaming"),
    ("screen", "filter.screen"),
    ("comics", "filter.comics"),
    ("music", "filter.music"),
];

struct Photo {
    title: String,
    subject: String,
    caption: String,
    image: Url,
}

struct Series {
    id: String,
    name: String,
    category: String,
    photos: Vec<Photo>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.jeffjenkinsphotography.com"
}

fn picture(s: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if u.path().starts_with("/assets/work/") && is_picture(&u) && u.fragment().is_none() {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r, "archive", "listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let labels = CATEGORIES
        .iter()
        .map(|(id, key)| label(r, key).map(|l| (*id, l)))
        .collect::<Result<Vec<_>>>()?;
    let options: Vec<_> = labels
        .iter()
        .map(|(id, name)| (*id, name.as_str()))
        .collect();
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "category",
            &label(r, "filter.category")?,
            "search",
            &options,
        )],
    ))
}

// WORKS is the photographer's literal portfolio data. Decode its string/number fields,
// never execute the surrounding site JavaScript.
fn take_object(mut s: &str) -> Result<(Value, &str)> {
    s = s.trim_start().strip_prefix('{').ok_or("parse_error")?;
    let mut object = serde_json::Map::new();
    loop {
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix('}') {
            return Ok((Value::Object(object), rest));
        }
        let (key, value) = s.split_once(':').ok_or("parse_error")?;
        let key = key.trim();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("parse_error");
        }
        // StreamDeserializer requires a JSON delimiter after primitive numbers.
        let value = value.trim_start();
        let mut values = serde_json::Deserializer::from_str(value).into_iter::<Value>();
        let item = values
            .next()
            .ok_or("parse_error")?
            .map_err(|_| "parse_error")?;
        if !item.is_string() && !item.is_number() {
            return Err("parse_error");
        }
        object.insert(key.to_string(), item);
        s = value[values.byte_offset()..].trim_start();
        if !s.starts_with('}') {
            s = s.strip_prefix(',').ok_or("parse_error")?;
        }
    }
}

fn stable_key(name: &str) -> String {
    name.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                char::from(b.to_ascii_lowercase())
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn collection() -> Result<Vec<Series>> {
    let raw = http(BASE)?;
    let (_, works) = raw.split_once("const WORKS=[").ok_or("parse_error")?;
    let (mut rows, _) = works.split_once("\n];").ok_or("parse_error")?;
    let mut out: Vec<Series> = Vec::new();
    let mut seen = BTreeSet::new();
    while !rows.trim().is_empty() {
        let (photo, rest) = take_object(rows)?;
        rows = rest.trim_start().strip_prefix(',').unwrap_or(rest);
        let title = photo["title"].as_str().unwrap_or("").trim();
        let series = photo["series"].as_str().unwrap_or("").trim();
        let category = photo["cat"].as_str().unwrap_or("");
        let key = stable_key(series);
        if title.is_empty()
            || key.is_empty()
            || !CATEGORIES
                .iter()
                .any(|(id, _)| *id == category && !id.is_empty())
        {
            continue;
        }
        let Some(img) = photo["img"].as_str().and_then(|s| picture(s).ok()) else {
            continue;
        };
        if !seen.insert(img.clone()) {
            continue;
        }
        let p = Photo {
            title: title.into(),
            image: img,
            subject: photo["cosplay"].as_str().unwrap_or("").into(),
            caption: photo["alt"].as_str().unwrap_or("").into(),
        };
        if let Some(group) = out.iter_mut().find(|g| g.id == key) {
            if group.name != series || group.category != category {
                return Err("parse_error");
            }
            group.photos.push(p);
        } else {
            out.push(Series {
                id: key,
                name: series.into(),
                category: category.into(),
                photos: alloc::vec![p],
            });
        }
    }
    if out.is_empty() {
        Err("parse_error")
    } else {
        Ok(out)
    }
}

fn display(s: &Series) -> Value {
    let mut m = item(&s.id, &s.name, s.photos[0].image.as_str());
    m["url"] = json!(PORTFOLIO);
    m["authors"] = json!(["Jeff Jenkins"]);
    m["tags"] = json!(["Cosplay", s.category]);
    m["status"] = json!("completed");
    m
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let mut rows = collection()?;
    if search {
        let args = &v["args"];
        let category = port_support::filter(args, "category", CATEGORIES)?;
        let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        rows.retain(|s| {
            (category.is_empty() || s.category == category)
                && (s.name.to_lowercase().contains(&q)
                    || s.photos.iter().any(|p| {
                        [&p.title, &p.subject, &p.caption]
                            .iter()
                            .any(|t| t.to_lowercase().contains(&q))
                    }))
        });
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (rows.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        rows.iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(display)
            .collect(),
        next,
    ))
}

fn series(id: &str) -> Result<Series> {
    if id.is_empty() || id.len() > 140 || stable_key(id) != id {
        return Err("invalid_request");
    }
    collection()?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let s = series(args_id(v, "mangaId")?)?;
    let mut m = display(&s);
    m["description"] = json!(s
        .photos
        .iter()
        .map(|p| p.caption.as_str())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n"));
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let s = series(args_id(v, "mangaId")?)?;
    // Keep the source's native sequence; one plate is one chapter in the grouped series.
    Ok(s.photos
        .iter()
        .enumerate()
        .map(|(order, p)| C {
            id: format!("photo:{}", p.image.path()),
            title: p.title.clone(),
            url: PORTFOLIO.into(),
            order,
            count: Some(1),
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let path = chapter.strip_prefix("photo:").ok_or("invalid_request")?;
    let u = picture(path)?;
    if u.path() != path {
        return Err("invalid_request");
    }
    Ok(alloc::vec![page_value(chapter, "0", 0, u.as_str())])
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
