const ARCHIVE: &str = "https://fetistov.com/en/cosplay-art-photo/";
const ORIENTATION: &[(&str, &str)] = &[
    ("", "any"),
    ("portrait", "portrait"),
    ("landscape", "landscape"),
];
const ORDER: &[(&str, &str)] = &[("", "site"), ("reverse", "reverse")];
const PAGE_SIZE: usize = 9;

struct Photo {
    id: String,
    character: String,
    character_label: String,
    cosplayer: String,
    orientation: String,
    search: String,
    thumbnail: Url,
    full: Url,
}
struct Collection {
    id: String,
    title: String,
    photos: Vec<Photo>,
}

fn allowed_image_host(host: &str) -> bool {
    host == "fetistov.com"
}

fn picture(s: &str) -> Result<Url> {
    let url = image_url(port_support::absolute(BASE, s)?.as_str())?;
    if url.path().starts_with("/images/art-photos-web/")
        && is_picture(&url)
        && url.fragment().is_none()
    {
        Ok(url)
    } else {
        Err("invalid_request")
    }
}

fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("parse_error")
}

fn stable_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 120
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn archive() -> Result<Vec<Collection>> {
    let doc = http(ARCHIVE)?;
    // This is the exact data node read by the site's public lightbox.
    let raw = doc
        .split_once("data-art-photo-data>")
        .and_then(|(_, tail)| tail.split_once("</script>"))
        .map(|(json, _)| json)
        .ok_or("parse_error")?;
    let data: Value = serde_json::from_str(raw).map_err(|_| "parse_error")?;
    let photos = data["photos"].as_array().ok_or("parse_error")?;
    let mut groups: Vec<Collection> = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in photos {
        let id = field(entry, "slug")?;
        let fandom = field(entry, "fandom")?;
        let character = field(entry, "character")?;
        if ![id, fandom, character].into_iter().all(stable_id) || !seen.insert(id) {
            continue;
        }
        let label = field(entry, "fandomLabel")?;
        let Ok(full) = field(entry, "fullscreen").and_then(picture) else {
            continue;
        };
        let thumbnail = field(entry, "thumbnail2x")
            .and_then(picture)
            .unwrap_or_else(|_| full.clone());
        let p = Photo {
            id: id.into(),
            character: character.into(),
            character_label: field(entry, "characterLabel")?.into(),
            cosplayer: entry["cosplayerLabel"].as_str().unwrap_or("").into(),
            orientation: entry["orientation"].as_str().unwrap_or("").into(),
            search: entry["search"].as_str().unwrap_or("").to_lowercase(),
            thumbnail,
            full,
        };
        if let Some(c) = groups.iter_mut().find(|x| x.id == fandom) {
            c.photos.push(p);
        } else {
            groups.push(Collection {
                id: fandom.into(),
                title: label.into(),
                photos: alloc::vec![p],
            });
        }
    }
    if groups.is_empty() {
        return Err("parse_error");
    }
    Ok(groups)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        alloc::vec![
            localized_filter(
                r,
                "orientation",
                "filter.orientation",
                &[
                    ("", "filter.any"),
                    ("portrait", "filter.portrait"),
                    ("landscape", "filter.landscape")
                ]
            )?,
            localized_filter(
                r,
                "order",
                "filter.order",
                &[("", "filter.site"), ("reverse", "filter.reverse")]
            )?
        ],
    ))
}

fn display(c: &Collection, orientation: &str) -> Value {
    let cover = c
        .photos
        .iter()
        .find(|p| orientation.is_empty() || p.orientation == orientation)
        .unwrap_or(&c.photos[0]);
    let mut result = item(&c.id, &c.title, cover.thumbnail.as_str());
    result["authors"] = json!(["Ruslan Fetistov"]);
    result["tags"] = json!(["Cosplay"]);
    result["status"] = json!("completed");
    result
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let orientation = if search {
        port_support::filter(args, "orientation", ORIENTATION)?
    } else {
        ""
    };
    let order = if search {
        port_support::filter(args, "order", ORDER)?
    } else {
        ""
    };
    let mut groups = archive()?;
    if search {
        groups.retain(|c| {
            let title_matches = c.title.to_lowercase().contains(&q);
            c.photos.iter().any(|p| {
                (orientation.is_empty() || p.orientation == orientation)
                    && (title_matches || p.search.contains(&q))
            })
        });
        if order == "reverse" {
            groups.reverse();
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    let out = groups
        .iter()
        .skip(start)
        .take(PAGE_SIZE)
        .map(|c| display(c, orientation))
        .collect();
    Ok(list_out(
        out,
        (groups.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn collection(id: &str) -> Result<Collection> {
    if !stable_id(id) {
        return Err("invalid_request");
    }
    archive()?
        .into_iter()
        .find(|x| x.id == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let c = collection(args_id(v, "mangaId")?)?;
    let mut value = display(&c, "");
    value["url"] = json!(format!("{ARCHIVE}?photo={}#art-gallery", c.photos[0].id));
    let entries: BTreeSet<String> = c
        .photos
        .iter()
        .filter(|p| !p.cosplayer.is_empty())
        .map(|p| format!("{} — {}", p.character_label, p.cosplayer))
        .collect();
    value["description"] = json!(entries.into_iter().collect::<Vec<_>>().join("\n"));
    Ok(value)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let c = collection(args_id(v, "mangaId")?)?;
    let mut rows: Vec<C> = Vec::new();
    for p in c.photos {
        let id = format!("character:{}:{}", c.id, p.character);
        if let Some(row) = rows.iter_mut().find(|x| x.id == id) {
            row.count = row.count.map(|n| n + 1);
            continue;
        }
        rows.push(C {
            id,
            title: p.character_label,
            url: format!("{ARCHIVE}?photo={}#art-gallery", p.id),
            order: rows.len(),
            count: Some(1),
        });
    }
    Ok(rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let (fandom, character) = id
        .strip_prefix("character:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    if !stable_id(character) {
        return Err("invalid_request");
    }
    let c = collection(fandom)?;
    Ok(c.photos
        .iter()
        .filter(|p| p.character == character)
        .enumerate()
        .map(|(i, p)| page_value(id, &p.id, i, p.full.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
