const API: &str = "https://api.namicomi.com";
const INCLUDES: &[&str] = &[
    "cover_art",
    "organization",
    "tag",
    "primary_tag",
    "secondary_tag",
];
fn valid(s: &str) -> Result<&str> {
    if s.len() == 8 && s.bytes().all(|c| c.is_ascii_alphanumeric()) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn localized(v: &Value) -> String {
    v.get(LANG)
        .and_then(Value::as_str)
        .or_else(|| v["en"].as_str())
        .or_else(|| {
            v.as_object()
                .and_then(|m| m.values().find_map(Value::as_str))
        })
        .unwrap_or("")
        .to_string()
}
fn api(path: &str, pairs: &[(&str, String)]) -> Result<Value> {
    let mut u = Url::parse(&format!("{API}{path}")).map_err(|_| "invalid_request")?;
    for (k, v) in pairs {
        u.query_pairs_mut().append_pair(k, v);
    }
    jget(u.as_str())
}
fn includes() -> Vec<(&'static str, String)> {
    INCLUDES
        .iter()
        .map(|x| ("includes[]", x.to_string()))
        .collect()
}
fn relation<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v["relationships"]
        .as_array()?
        .iter()
        .find(|x| x["type"].as_str() == Some(k))
}
fn project(v: &Value) -> Result<Value> {
    let a = &v["attributes"];
    if !safe_comic(a) {
        return Err("permission_denied");
    };
    let id = valid(v["id"].as_str().ok_or("parse_error")?)?;
    let mut covers = v["relationships"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter(|x| x["type"] == "cover_art")
        .collect::<Vec<_>>();
    covers.sort_by_key(|x| {
        if x["attributes"]["locale"] == LANG {
            0
        } else if x["attributes"]["locale"] == "en" {
            1
        } else {
            2
        }
    });
    let file = covers
        .first()
        .and_then(|x| x["attributes"]["fileName"].as_str())
        .ok_or("parse_error")?;
    let cover = image_request(&format!(
        "https://uploads.namicomi.com/covers/{id}/{file}.512.jpg"
    ))?;
    let mut m = item(
        &format!("namicomi:hu:{id}"),
        &localized(&a["title"]),
        &cover,
    );
    m["description"] = json!(localized(&a["description"]));
    m["url"] = json!(format!("{BASE}/hu/title/{id}"));
    m["status"] = json!(a["publicationStatus"].as_str().unwrap_or("unknown"));
    m["authors"] = relation(v, "organization")
        .and_then(|x| x["attributes"]["name"].as_str())
        .map_or(json!([]), |s| json!([s]));
    m["tags"] = json!(v["relationships"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter(|x| matches!(
            x["type"].as_str(),
            Some("tag" | "primary_tag" | "secondary_tag")
        ))
        .map(|x| localized(&x["attributes"]["name"]))
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>());
    Ok(m)
}
fn safe_comic(a: &Value) -> bool {
    a["contentRating"].as_str() == Some("safe")
        && matches!(
            a["type"].as_str(),
            Some("manga" | "comic" | "manhua" | "manwha")
        )
}
fn require_safe_title(id: &str) -> Result<()> {
    // Apply the catalogue's boundary to direct/imported chapter calls too.
    let title = api(&format!("/title/{id}"), &[])?;
    if title["data"]["id"].as_str() != Some(id) || !safe_comic(&title["data"]["attributes"]) {
        return Err("permission_denied");
    }
    Ok(())
}
const SORTS: &[(&str, &str)] = &[
    ("views", "sort.views"),
    ("publishedAt", "sort.new"),
    ("followCount", "sort.follows"),
    ("chapterCount", "sort.chapters"),
    ("rating", "sort.rating"),
];
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        vec![
            select(
                r,
                "status",
                "filter.status",
                &[
                    ("", "filter.all"),
                    ("ongoing", "status.ongoing"),
                    ("completed", "status.completed"),
                    ("hiatus", "status.hiatus"),
                    ("cancelled", "status.cancelled"),
                ],
                "",
            )?,
            select(r, "sort", "filter.sort", SORTS, "views")?,
            select(
                r,
                "direction",
                "filter.direction",
                &[("desc", "sort.desc"), ("asc", "sort.asc")],
                "desc",
            )?,
        ],
    )
}
fn settings(r: &[u8]) -> Result<Value> {
    let mut f = select(
        r,
        "imageQuality_hu",
        "setting.quality",
        &[
            ("medium", "quality.medium"),
            ("high", "quality.high"),
            ("source", "quality.source"),
            ("low", "quality.low"),
        ],
        "medium",
    )?;
    f["kind"] = json!("select");
    Ok(
        json!({"settings":[f,{"id":"showLockedChapters_hu","kind":"toggle","default":"false","name":label(r,"setting.locked")?},{"id":"chapterOrder_hu","kind":"select","default":"asc","name":label(r,"setting.chapter_order")?,"options":[{"value":"asc","label":label(r,"sort.asc")?},{"value":"desc","label":label(r,"sort.desc")?}]}]}),
    )
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let mut pairs = includes();
    for t in ["manga", "comic", "manhua", "manwha"] {
        pairs.push(("types[]", t.to_string()))
    }
    pairs.extend([
        ("availableTranslatedLanguages[]", LANG.to_string()),
        ("contentRatings[]", "safe".to_string()),
        ("hasAvailableChapters", "true".to_string()),
        ("limit", "20".to_string()),
        ("offset", ((p - 1) * 20).to_string()),
    ]);
    let mut order = if v["args"]["listingId"] == "latest" {
        "publishedAt"
    } else {
        "views"
    };
    let mut dir = "desc";
    if search {
        let f = &v["args"]["filters"];
        let q = v["args"]["query"].as_str().unwrap_or("").trim();
        if !q.is_empty() {
            pairs.push(("title", q.to_string()))
        };
        let s = port_support::filter(
            &v["args"],
            "status",
            &[
                ("", ""),
                ("ongoing", ""),
                ("completed", ""),
                ("hiatus", ""),
                ("cancelled", ""),
            ],
        )?;
        if !s.is_empty() {
            pairs.push(("publicationStatuses[]", s.to_string()))
        };
        order = f["sort"].as_str().unwrap_or("views");
        if !SORTS.iter().any(|(x, _)| *x == order) {
            return Err("invalid_request");
        };
        dir = f["direction"].as_str().unwrap_or("desc");
        if !["asc", "desc"].contains(&dir) {
            return Err("invalid_request");
        }
    };
    let k = format!("order[{order}]");
    pairs.push((&k, dir.to_string()));
    let j = api("/title/search", &pairs)?;
    let rows = j["data"].as_array().ok_or("parse_error")?;
    let xs = rows
        .iter()
        .filter(|x| x["attributes"]["contentRating"] == "safe")
        .map(project)
        .collect::<Result<Vec<_>>>()?;
    let total = j["meta"]["total"].as_u64().ok_or("parse_error")? as usize;
    Ok(list_out(
        xs,
        if p * 20 < total { Some(p + 1) } else { None },
    ))
}
fn mid(v: &Value) -> Result<&str> {
    valid(
        args_id(v, "mangaId")?
            .strip_prefix("namicomi:hu:")
            .ok_or("invalid_request")?,
    )
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = mid(v)?;
    project(&api(&format!("/title/{id}"), &includes())?["data"])
}
fn access(ids: &[String]) -> Result<Value> {
    if ids.is_empty() {
        return Ok(json!({}));
    };
    if ids.len() > 200 {
        return Err("result_too_large");
    };
    let entities = ids
        .iter()
        .map(|x| json!({"entityId":x,"entityType":"chapter"}))
        .collect::<Vec<_>>();
    let j: Value = serde_json::from_str(&http(
        &format!("{API}/gating/check"),
        Some(json!({"entities":entities})),
    )?)
    .map_err(|_| "parse_error")?;
    let m = j["data"]["attributes"]["map"].clone();
    if !m.is_object() || ids.iter().any(|x| !m[x].is_boolean()) {
        return Err("parse_error");
    };
    Ok(m)
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let id = mid(v)?;
    require_safe_title(id)?;
    let mut rows = Vec::new();
    let mut offset = 0;
    loop {
        let j = api(
            "/chapter",
            &[
                ("titleId", id.to_string()),
                ("translatedLanguages[]", LANG.to_string()),
                ("includes[]", "organization".to_string()),
                ("order[volume]", "desc".to_string()),
                ("order[chapter]", "desc".to_string()),
                ("limit", "200".to_string()),
                ("offset", offset.to_string()),
            ],
        )?;
        let a = j["data"].as_array().ok_or("parse_error")?;
        let total = j["meta"]["total"].as_u64().ok_or("parse_error")? as usize;
        if a.is_empty() && offset < total {
            return Err("parse_error");
        };
        rows.extend(a.iter().cloned());
        offset += a.len();
        if offset >= total {
            break;
        };
        if offset > 8000 {
            return Err("result_too_large");
        }
    }
    let mut allowed = json!({});
    for chunk in rows.chunks(200) {
        let ids = chunk
            .iter()
            .map(|x| x["id"].as_str().map(String::from).ok_or("parse_error"))
            .collect::<Result<Vec<_>>>()?;
        let m = access(&ids)?;
        allowed
            .as_object_mut()
            .ok_or("parse_error")?
            .extend(m.as_object().ok_or("parse_error")?.clone());
    }
    let mut cs = Vec::new();
    let show = v["settings"]["showLockedChapters_hu"].as_bool() == Some(true);
    rows.reverse();
    for x in rows {
        let cid = valid(x["id"].as_str().ok_or("parse_error")?)?;
        if x["attributes"]["translatedLanguage"] != LANG {
            return Err("parse_error");
        };
        if !x["relationships"]
            .as_array()
            .ok_or("parse_error")?
            .iter()
            .any(|r| r["type"] == "title" && r["id"] == id)
        {
            return Err("parse_error");
        };
        let locked = allowed[cid] != true;
        if locked && !show {
            continue;
        };
        let a = &x["attributes"];
        let title = format!(
            "{}{}{}",
            if locked { "🔒 " } else { "" },
            a["chapter"].as_str().unwrap_or(""),
            a["name"]
                .as_str()
                .map_or(String::new(), |s| format!(" · {s}"))
        );
        cs.push(C {
            id: format!("namicomich:hu:{id}:{cid}"),
            title,
            url: format!("{BASE}/hu/chapter/{cid}"),
            count: a["pages"].as_u64().map(|n| n as usize),
            order: cs.len(),
            locked,
        });
    }
    if v["settings"]["chapterOrder_hu"].as_str() == Some("desc") {
        cs.reverse();
    }
    Ok((cs, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let cid = args_id(v, "chapterId")?
        .strip_prefix("namicomich:hu:")
        .ok_or("invalid_request")?;
    let (w, c) = cid.split_once(':').ok_or("invalid_request")?;
    valid(w)?;
    valid(c)?;
    require_safe_title(w)?;
    let chapter = api(&format!("/chapter/{c}"), &[])?;
    let chapter = &chapter["data"];
    if chapter["id"].as_str() != Some(c)
        || chapter["attributes"]["translatedLanguage"].as_str() != Some(LANG)
        || !chapter["relationships"]
            .as_array()
            .ok_or("parse_error")?
            .iter()
            .any(|r| r["type"] == "title" && r["id"] == w)
    {
        return Err("invalid_request");
    }
    if access(&[c.to_string()])?[c] != true {
        return Err("chapter_locked");
    };
    let j = api(
        &format!("/images/chapter/{c}"),
        &[("newQualities", "true".to_string())],
    )?;
    let d = &j["data"];
    if d["baseUrl"] != "https://uploads.namicomi.com" {
        return Err("parse_error");
    };
    let hash = d["hash"].as_str().ok_or("parse_error")?;
    if hash.len() != 32 || !hash.bytes().all(|x| x.is_ascii_hexdigit()) {
        return Err("parse_error");
    };
    let q = v["settings"]["imageQuality_hu"]
        .as_str()
        .unwrap_or("medium");
    if !["medium", "high", "source", "low"].contains(&q) {
        return Err("invalid_request");
    };
    d[q].as_array()
        .ok_or("parse_error")?
        .iter()
        .map(|x| {
            let f = x["filename"].as_str().ok_or("parse_error")?;
            if f.contains('/')
                || !f
                    .bytes()
                    .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'.' | b'-' | b'_'))
            {
                return Err("parse_error");
            };
            image_request(&format!(
                "https://uploads.namicomi.com/chapter/{c}/{hash}/{q}/{f}"
            ))
        })
        .collect()
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https" || u.host_str() != Some("uploads.namicomi.com") {
        return Err("invalid_request");
    };
    Ok(u.to_string())
}
