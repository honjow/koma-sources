fn numeric(s: &str) -> Result<&str> {
    s.parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .map(|_| s)
        .ok_or("invalid_request")
}
fn safe(s: &str) -> bool {
    ![
        "成人向け",
        "18禁",
        "エロ",
        "セックス",
        "性行為",
        "凌辱",
        "淫",
        "発情",
        "セフレ",
        "快楽",
        "インゴシマ",
        "カムゴロシ",
    ]
    .iter()
    .any(|w| s.contains(w))
}
fn graph(kind: &str) -> Result<Value> {
    let query=match kind {
  "ranking"=>"query Ranking { featured { sections { ... on RankingSection { items { mangaID title } } } } }",
  "arrivals"=>"query NewArrivals { featured { sections { ... on NewArrivalsSection { items { mangaID title } } } } }",
  _=>"query Search { honshiMangas { mangaID title searchKeywords } }"
 };
    let v: Value = serde_json::from_str(&http(
        &format!("{BASE}/api/honshi/graphql"),
        Some(json!({"query":query})),
    )?)
    .map_err(|_| "parse_error")?;
    if v["errors"].is_array() {
        return Err("parse_error");
    }
    Ok(v["data"].clone())
}
fn as_item(v: &Value) -> Result<Value> {
    let id = text(&v["mangaID"]);
    numeric(&id)?;
    let mut x=item(&id,v["title"].as_str().ok_or("parse_error")?,&format!("https://image-c.cdn.mangabox.me/image/upload/manga_episode_grid/manga_episode_grid_{id}.png"));
    x["url"] = json!(format!("{BASE}/reader/{id}/episodes/"));
    Ok(x)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let kind = if search {
        port_support::filter(
            a,
            "catalog",
            &[("all", ""), ("ranking", ""), ("arrivals", "")],
        )?
    } else if a["listingId"].as_str() == Some("latest") {
        "arrivals"
    } else {
        "ranking"
    };
    let kind = if kind.is_empty() { "all" } else { kind };
    let d = graph(kind)?;
    let mut rows = if kind == "all" {
        d["honshiMangas"].as_array().ok_or("parse_error")?.clone()
    } else {
        d["featured"]["sections"]
            .as_array()
            .ok_or("parse_error")?
            .iter()
            .filter_map(|s| s["items"].as_array())
            .flatten()
            .cloned()
            .collect()
    };
    let mut seen = BTreeSet::new();
    rows.retain(|x| safe(x["title"].as_str().unwrap_or("")) && seen.insert(text(&x["mangaID"])));
    if search {
        let q = a["query"].as_str().unwrap_or("").trim().to_lowercase();
        rows.retain(|x| {
            x["title"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains(&q)
                || x["searchKeywords"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|s| s.as_str().is_some_and(|s| s.to_lowercase().contains(&q)))
                })
        });
        let order = port_support::filter(a, "order", &[("provider", ""), ("az", ""), ("za", "")])?;
        if order == "az" || order == "za" {
            rows.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str()));
            if order == "za" {
                rows.reverse();
            }
        }
    }
    // Original ranking is short; paginate its complete real ranking, never repeat
    // the first page or silently substitute the all-catalog for page two.
    let limit = if kind == "ranking" { 3 } else { 15 };
    let more = p * limit < rows.len();
    Ok(list_out(
        rows.iter()
            .skip((p - 1) * limit)
            .take(limit)
            .map(as_item)
            .collect::<Result<_>>()?,
        more.then_some(p + 1),
    ))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        alloc::vec![
            select(
                r,
                "catalog",
                "filter.catalog",
                &[
                    ("all", "filter.all"),
                    ("ranking", "filter.ranking"),
                    ("arrivals", "filter.arrivals")
                ],
                "all"
            )?,
            select(
                r,
                "order",
                "filter.order",
                &[
                    ("provider", "filter.provider"),
                    ("az", "filter.az"),
                    ("za", "filter.za")
                ],
                "provider"
            )?
        ],
    )
}
fn work(mid: &str) -> Result<Value> {
    numeric(mid)?;
    let s = http(
        &format!("{BASE}/api/honshi/jsonrpc"),
        Some(
            json!({"jsonrpc":"2.0","method":"get_all_episodes_by_manga_id","params":{"mangaId":mid,"withTags":1}}),
        ),
    )?;
    let v: Value = serde_json::from_str(&s).map_err(|_| "parse_error")?;
    let d = &v["result"];
    if text(&d["id"]) != mid {
        return Err("not_found");
    }
    if !safe(&format!(
        "{} {} {}",
        d["title"], d["description"], d["tags"]
    )) {
        return Err("forbidden");
    }
    Ok(d.clone())
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let d = work(mid)?;
    let mut x = as_item(&json!({"mangaID":d["id"],"title":d["title"]}))?;
    x["description"] = json!(clean(d["description"].as_str().unwrap_or("")));
    x["authors"] = json!(d["authors"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|a| a["name"].as_str())
        .collect::<Vec<_>>());
    let mut tags = Vec::new();
    for key in ["genre", "subgenre", "original"] {
        if let Some(a) = d["tags"][key].as_array() {
            tags.extend(
                a.iter()
                    .filter_map(|x| x["name"].as_str())
                    .map(String::from),
            );
        }
    }
    x["tags"] = json!(tags);
    // The API's seriesExpiredDate is a storefront lifetime, not a completed flag.
    // Do not fabricate a publication status from that field.
    x["status"] = json!("unknown");
    Ok(x)
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let d = work(mid)?;
    let a = d["episodes"].as_array().ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (i, e) in a.iter().enumerate().rev() {
        let id = text(&e["id"]);
        numeric(&id)?;
        if !seen.insert(id.clone()) {
            continue;
        }
        let title = e["displayVolume"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| {
                label(r, "chapter.number")
                    .unwrap_or_else(|_| String::from("{number}"))
                    .replace("{number}", &text(&e["volume"]))
            });
        out.push(C {
            id: id.clone(),
            title,
            url: format!("{BASE}/reader/{mid}/episodes/{id}/"),
            count: None,
            order: i,
        });
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = numeric(args_id(v, "chapterId")?)?;
    if let Some(mid) = v["args"]["mangaId"].as_str() {
        work(mid)?;
    }
    let raw = http(&format!("{BASE}/api/honshi/episode/{id}/images"), None).map_err(|e| {
        if matches!(e, "not_found" | "auth_required" | "forbidden") {
            "chapter_locked"
        } else {
            e
        }
    })?;
    let d: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
    let mask = d["mask"]
        .as_i64()
        .filter(|m| (-128..=255).contains(m))
        .ok_or("parse_error")? as u8;
    d["imageUrls"]
        .as_array()
        .ok_or("chapter_locked")?
        .iter()
        .map(|s| {
            let u = validated(s.as_str().ok_or("parse_error")?)?;
            if let Some(mid) = v["args"]["mangaId"].as_str() {
                if !u.path().contains(&format!("/magazine_episode/{mid}/")) {
                    return Err("invalid_request");
                }
            }
            let mut u = u;
            u.set_fragment(Some(&format!("{mask:02x}")));
            Ok(u.into())
        })
        .collect()
}
fn validated(raw: &str) -> Result<Url> {
    let u = Url::parse(raw).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !matches!(
            u.host_str(),
            Some("image.cdn.mangabox.me" | "image-c.cdn.mangabox.me")
        )
        || u.path().to_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    }
    Ok(u)
}
fn image_request(raw: &str, r: &[u8]) -> Result<Value> {
    let mut u = validated(raw)?;
    let key = u.fragment().map(String::from);
    let is_body = u.path().starts_with("/static/content/magazine_episode/");
    u.set_fragment(None);
    let mut out = json!({"imageRequest":{"url":u.as_str(),"headers":{"Referer":BASE}}});
    if is_body {
        let key = key
            .filter(|s| s.len() == 2 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or("invalid_request")?;
        if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
            return Err("host_feature_required");
        }
        out["requiredImageDecode"] = json!({"kind":"wasm_image_v1","bytes":key});
    } else if key.is_some() {
        return Err("invalid_request");
    }
    Ok(out)
}
