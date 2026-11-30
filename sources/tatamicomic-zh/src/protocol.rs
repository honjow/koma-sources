const SECTIONS: &[&str] = &["serials", "shorts", "archive"];
const WORK: &str = "tatami:work:";
const CHAPTER: &str = "tatami:chapter:";

fn listings(r: &[u8]) -> Result<Value> {
    let rows = SECTIONS
        .iter()
        .map(|s| listing(r, s, &format!("listing.{s}")))
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"listings":rows}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "section",
            "filter.section",
            &[
                ("", "filter.all"),
                ("serials", "listing.serials"),
                ("shorts", "listing.shorts"),
                ("archive", "listing.archive"),
            ],
        )?],
    ))
}

fn catalog() -> Result<Value> {
    let payload: Value = serde_json::from_str(&http(&format!("{BASE}/tatami-content.php"))?)
        .map_err(|_| "parse_error")?;
    if payload["status"] != "ok" || payload["content"]["version"] != 1 {
        return Err("parse_error");
    }
    Ok(payload)
}

fn section<'a>(payload: &'a Value, key: &str) -> Result<&'a [Value]> {
    payload["content"]["sections"][key]["works"]
        .as_array()
        .map(Vec::as_slice)
        .ok_or("parse_error")
}

fn slug(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 100
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')))
    .then_some(s)
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default().trim()
}

fn preferred<'a>(row: &'a Value, first: &str, fallback: &str) -> &'a str {
    let value = field(row, first);
    if value.is_empty() {
        field(row, fallback)
    } else {
        value
    }
}

fn allowed_image_host(host: &str) -> bool {
    host == "tatamicomic.org"
}

fn picture(raw: &str) -> Option<Url> {
    let u = port_support::absolute(BASE, raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.fragment().is_none()
        && is_picture(&u)
        && (u.path().starts_with("/tatami-content-uploads/")
            || u.path().starts_with("/cms/bl-content/uploads/pages/")))
    .then_some(u)
}

fn works_url(key: &str, work: &str, chapter: &str) -> String {
    format!("{BASE}/#{key}/{work}/{chapter}")
}

fn card(key: &str, work: &str, record: &Value) -> Option<Value> {
    let title = preferred(record, "collectionTitle", "title");
    let chapter = record["chapters"]
        .as_array()?
        .iter()
        .find(|c| c["type"] == "manga")?;
    let entry = slug(field(chapter, "slug"))?;
    if title.is_empty() {
        return None;
    }
    let cover = picture(field(record, "cover"));
    let mut row = item(
        &format!("{WORK}{key}:{work}"),
        title,
        cover.as_ref().map_or("", Url::as_str),
    );
    row["status"] = json!(if key == "serials" {
        "ongoing"
    } else {
        "completed"
    });
    row["url"] = json!(works_url(key, work, entry));
    let author = field(record, "meta")
        .split('/')
        .nth(1)
        .unwrap_or_default()
        .trim();
    if !author.is_empty() {
        row["authors"] = json!([author]);
    }
    let info = field(record, "summary");
    if !info.is_empty() {
        row["description"] = json!(info);
    }
    Some(row)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let selected = if search {
        filter_value(v, "section", SECTIONS)?
    } else {
        let key = v["args"]["listingId"].as_str().unwrap_or("serials");
        if !SECTIONS.contains(&key) {
            return Err("invalid_request");
        }
        key
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let payload = catalog()?;
    let mut items = Vec::new();
    for key in SECTIONS
        .iter()
        .copied()
        .filter(|key| selected.is_empty() || selected == *key)
    {
        let mut seen = BTreeSet::new();
        for row in section(&payload, key)? {
            let Some(work) = slug(field(row, "slug")) else {
                continue;
            };
            if !seen.insert(work) {
                continue;
            }
            if let Some(card) = card(key, work, row) {
                if card["title"]
                    .as_str()
                    .is_some_and(|title| title.to_lowercase().contains(&q))
                    || card["authors"].as_array().is_some_and(|authors| {
                        authors
                            .iter()
                            .any(|x| x.as_str().is_some_and(|a| a.to_lowercase().contains(&q)))
                    })
                {
                    items.push(card);
                }
            }
        }
    }
    browse_page(v, items, 8)
}

fn identity(raw: &str) -> Result<(&str, &str)> {
    let (key, work) = raw.split_once(':').ok_or("invalid_request")?;
    if !SECTIONS.contains(&key) {
        return Err("invalid_request");
    }
    Ok((key, slug(work).ok_or("invalid_request")?))
}

fn work_id(v: &Value) -> Result<(&str, &str)> {
    identity(
        args_id(v, "mangaId")?
            .strip_prefix(WORK)
            .ok_or("invalid_request")?,
    )
}

fn details(v: &Value) -> Result<Value> {
    let (key, work) = work_id(v)?;
    let payload = catalog()?;
    section(&payload, key)?
        .iter()
        .find(|row| row["slug"] == work)
        .and_then(|row| card(key, work, row))
        .ok_or("not_found")
}

fn page_urls(c: &Value) -> Vec<Url> {
    // The site publishes an explicit cover page for some chapters. Leave the
    // declared count advisory when the actual published array is shorter.
    let mut urls: Vec<Url> = c["images"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| picture(v.as_str()?))
        .collect();
    if let Some(cover) = picture(field(c, "readerCover")) {
        if urls.first() != Some(&cover) {
            urls.insert(0, cover);
        }
    }
    urls
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let (key, work) = work_id(v)?;
    let payload = catalog()?;
    let mut chapters = Vec::new();
    let mut seen = BTreeSet::new();
    for row in section(&payload, key)?
        .iter()
        .filter(|row| row["slug"] == work)
    {
        for c in row["chapters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["type"] == "manga")
        {
            let Some(id) = slug(field(c, "slug")) else {
                continue;
            };
            let title = preferred(row, "collectionChapterTitle", "title");
            let count = page_urls(c).len();
            if title.is_empty() || count == 0 || !seen.insert(id) {
                continue;
            }
            chapters.push(C {
                id: format!("{CHAPTER}{key}:{work}:{id}"),
                title: title.into(),
                url: works_url(key, work, id),
                order: chapters.len(),
                count: Some(count),
            });
        }
    }
    Ok(chapters)
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let raw = chapter.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let (work, id) = raw.rsplit_once(':').ok_or("invalid_request")?;
    let (key, work) = identity(work)?;
    let id = slug(id).ok_or("invalid_request")?;
    let payload = catalog()?;
    let c = section(&payload, key)?
        .iter()
        .filter(|row| row["slug"] == work)
        .flat_map(|row| row["chapters"].as_array().into_iter().flatten())
        .find(|c| c["type"] == "manga" && c["slug"] == id)
        .ok_or("not_found")?;
    Ok(page_urls(c)
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
