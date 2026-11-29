fn ident(s: &str) -> Result<&str> {
    if s.is_empty() || s.len() > 100 || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("invalid_request");
    }
    Ok(s)
}
fn get_api(path: &str, pairs: &[(&str, String)]) -> Result<Value> {
    let mut u = Url::parse(&format!("{BASE}/api/{path}.json")).map_err(|_| "invalid_request")?;
    for (k, v) in pairs {
        if !v.is_empty() {
            u.query_pairs_mut().append_pair(k, v);
        }
    }
    jget(u.as_str())
}
fn included<'a>(v: &'a Value, id: &str) -> Result<&'a Value> {
    v["included"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["id"].as_str() == Some(id)))
        .ok_or("parse_error")
}
fn rel<'a>(x: &'a Value, k: &str) -> Option<&'a str> {
    x["relationships"][k]["data"]["id"].as_str()
}
fn name_of(v: &Value, x: &Value, k: &str) -> String {
    rel(x, k)
        .and_then(|id| included(v, id).ok())
        .and_then(|x| x["attributes"]["name"].as_str())
        .unwrap_or("")
        .to_string()
}
fn acceptable(v: &Value, x: &Value) -> bool {
    let mut labels = vec![
        name_of(v, x, "comic_genre"),
        x["attributes"]["title"].as_str().unwrap_or("").to_string(),
    ];
    for kind in ["official_tags", "original_tags"] {
        if let Some(a) = x["relationships"][kind]["data"].as_array() {
            for tag in a {
                if let Some(id) = tag["id"].as_str() {
                    if let Ok(t) = included(v, id) {
                        if let Some(n) = t["attributes"]["name"].as_str() {
                            labels.push(n.to_string())
                        }
                    }
                }
            }
        }
    }
    let joined = labels.join(" ").to_lowercase();
    x["attributes"]["locked"] != true
        && ![
            "セクシー",
            "成人向け",
            "18禁",
            "r-18",
            "r18",
            "エロ",
            "えろ",
            "官能",
            "ぱんちら",
            "盗撮",
            "ビキニ",
            "hentai",
            "nsfw",
        ]
        .iter()
        .any(|s| joined.contains(s))
}

fn project(v: &Value, x: &Value) -> Result<Value> {
    let a = &x["attributes"];
    let mid = ident(a["dir_name"].as_str().ok_or("parse_error")?)?;
    let image = rel(x, "thumbnail_image")
        .and_then(|id| included(v, id).ok())
        .and_then(|x| x["attributes"]["url"].as_str())
        .ok_or("parse_error")?;
    let mut out = item(
        mid,
        a["title"].as_str().ok_or("parse_error")?,
        &image_request(image)?,
    );
    out["authors"] = a["authors"].as_array().map_or(json!([]), |x| json!(x));
    out["description"] = json!(a["outline"].as_str().unwrap_or(""));
    out["status"] = json!(match a["finished"].as_bool() {
        Some(true) => "completed",
        Some(false) => "ongoing",
        _ => "unknown",
    });
    let genre = name_of(v, x, "comic_genre");
    out["tags"] = if genre.is_empty() {
        json!([])
    } else {
        json!([genre])
    };
    out["url"] = json!(format!("{BASE}/comics/{mid}"));
    Ok(out)
}
const GENRES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("青春・友情", "genre.youth"),
    ("恋愛", "filter.romance"),
    ("アクション・バトル", "filter.action"),
    ("ファンタジー・SF", "filter.fantasy"),
    ("ホラー・ミステリー", "genre.horror"),
    ("スポーツ", "genre.sports"),
    ("ギャグ・コメディ", "filter.comedy"),
    ("日常", "filter.daily"),
    ("家族・結婚", "genre.family"),
    ("動物", "filter.animals"),
    ("エッセイ・ノンフィクション", "filter.essay"),
    ("BL", "genre.bl"),
    ("百合", "genre.yuri"),
    ("お仕事もの", "genre.work"),
    ("グルメ", "filter.food"),
    ("歴史", "genre.history"),
    ("その他", "genre.other"),
];
const SORTS: &[(&str, &str)] = &[
    ("", "filter.popular"),
    ("last_episode_published_at", "filter.latest"),
    ("total_view_count", "filter.total"),
    ("loves_count", "filter.likes"),
    ("editor_requests_count", "filter.editor"),
];
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let mut pairs = vec![("page", p.to_string()), ("size", "20".to_string())];
    let path = if search {
        let sort = port_support::filter(a, "order", SORTS)?;
        let genre = port_support::filter(a, "genre", GENRES)?;
        pairs.push((
            "sort",
            if sort.is_empty() {
                "weekly_view_count".to_string()
            } else {
                sort.to_string()
            },
        ));
        pairs.push(("comic_genre", genre.to_string()));
        pairs.push((
            "keywords",
            a["query"].as_str().unwrap_or("").trim().to_string(),
        ));
        "comics/search"
    } else if a["listingId"].as_str() == Some("latest") {
        // The episode feed omits the comic cover and genre relationships.
        // Its public work-search counterpart provides full cards in the same
        // documented last-episode publication order, without N+1 detail fetches.
        pairs.push(("sort", "last_episode_published_at".to_string()));
        "comics/search"
    } else {
        pairs.push(("sort", "weekly_view_count".to_string()));
        "comics/search"
    };
    let d = get_api(path, &pairs)?;
    let refs = d["data"]["relationships"]["comics"]["data"]
        .as_array()
        .or_else(|| d["data"]["relationships"]["episodes"]["data"].as_array())
        .ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for r in refs {
        let entry = included(&d, r["id"].as_str().ok_or("parse_error")?)?;
        let work = if let Some(id) = rel(entry, "comic") {
            included(&d, id)?
        } else {
            entry
        };
        let selected = if search {
            port_support::filter(a, "genre", GENRES)?
        } else {
            ""
        };
        if !acceptable(&d, work)
            || (!selected.is_empty() && name_of(&d, work, "comic_genre") != selected)
        {
            continue;
        };
        let x = project(&d, work)?;
        if seen.insert(x["id"].as_str().ok_or("parse_error")?.to_string()) {
            out.push(x)
        }
    }
    let attrs = &d["data"]["attributes"];
    let more = attrs["current_page"].as_u64().ok_or("parse_error")?
        < attrs["total_page"].as_u64().ok_or("parse_error")?;
    Ok(list_out(out, more.then_some(p + 1)))
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = ident(args_id(v, "mangaId")?)?;
    let d = get_api(&format!("comics/{mid}"), &[])?;
    if !acceptable(&d, &d["data"]) {
        return Err("forbidden");
    };
    project(&d, &d["data"])
}
fn chapters(v: &Value, _r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = ident(args_id(v, "mangaId")?)?;
    details(v, &[])?;
    let d = get_api(&format!("comics/{mid}/episodes"), &[])?;
    let a = d["data"].as_array().ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut rows = a.iter().collect::<Vec<_>>();
    rows.sort_by_key(|x| x["attributes"]["sort_volume"].as_i64().unwrap_or(0));
    let mut out = Vec::new();
    for (i, x) in rows.into_iter().enumerate().rev() {
        let a = &x["attributes"];
        let key = ident(a["key"].as_str().ok_or("parse_error")?)?;
        if !seen.insert(key.to_string()) {
            return Err("parse_error");
        };
        let n = a["sort_volume"].as_u64().ok_or("parse_error")?;
        let title = format!(
            "{} {}",
            a["volume"].as_str().unwrap_or(""),
            a["title"].as_str().unwrap_or("")
        )
        .trim()
        .to_string();
        out.push(C {
            id: format!("{mid}/{key}"),
            title: if title.is_empty() {
                n.to_string()
            } else {
                title
            },
            url: format!("{BASE}/comics/{mid}/{n}"),
            count: None,
            order: i,
        })
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let (mid, key) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    ident(mid)?;
    ident(key)?;
    if v["args"]["mangaId"].as_str().is_some_and(|s| s != mid) {
        return Err("invalid_request");
    };
    let mut w = v.clone();
    w["args"]["mangaId"] = json!(mid);
    details(&w, &[])?;
    let catalog = get_api(&format!("comics/{mid}/episodes"), &[])?;
    let row = catalog["data"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .find(|x| x["attributes"]["key"].as_str() == Some(key))
        .ok_or("not_found")?;
    let n = row["attributes"]["sort_volume"]
        .as_u64()
        .ok_or("parse_error")?;
    let d = get_api(&format!("comics/{mid}/episodes/{n}/viewer"), &[])?;
    if d["sort_volume"].as_u64() != Some(n) {
        return Err("parse_error");
    };
    let mut pages = d["episode_pages"]
        .as_array()
        .ok_or("chapter_unavailable")?
        .iter()
        .collect::<Vec<_>>();
    if d["page_count"].as_u64() != Some(pages.len() as u64) {
        return Err("parse_error");
    };
    pages.sort_by_key(|x| x["order_index"].as_u64().unwrap_or(0));
    if !pages
        .iter()
        .enumerate()
        .all(|(i, x)| x["order_index"].as_u64() == Some(i as u64 + 1))
    {
        return Err("parse_error");
    };
    pages
        .into_iter()
        .map(|p| image_request(p["image"]["original_url"].as_str().ok_or("parse_error")?))
        .collect()
}

fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    let host = u.host_str().ok_or("invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !(host == "res.cloudinary.com" && u.path().starts_with("/damtwm3df/image/upload/"))
        || u.path().to_ascii_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        vec![
            select(r, "genre", "filter.genre", GENRES, "")?,
            select(r, "order", "filter.order", SORTS, "")?,
        ],
    )
}
fn settings(_r: &[u8]) -> Result<Value> {
    Ok(json!({"settings":[]}))
}
