const ORDER_KEY: &str = "chapterOrder_polaris";
fn text(n: &Node, s: &str) -> String {
    n.one(s).and_then(|x| x.text().ok()).unwrap_or_default()
}
fn slug(s: &str) -> Result<&str> {
    if !s.is_empty()
        && s.len() < 100
        && s.bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'-' || x == b'_')
    {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn official(s: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, s)?;
    if u.scheme() != "https" || u.host_str() != Some("kirapo.jp") {
        return Err("invalid_request");
    };
    Ok(u)
}
fn mid(v: &Value) -> Result<&str> {
    slug(
        args_id(v, "mangaId")?
            .strip_prefix("polaris:")
            .ok_or("invalid_request")?,
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut fs = vec![
        select(
            r,
            "range",
            "filter.range",
            &[("all", "range.all"), ("recent", "range.recent")],
            "all",
        )?,
        select(
            r,
            "order",
            "filter.order",
            &[("site", "sort.site"), ("title", "sort.title")],
            "site",
        )?,
    ];
    for f in &mut fs {
        f["scope"] = json!("search")
    }
    let mut v = json!({"filters":fs});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        v["useSearchForFilters"] = json!(true)
    };
    Ok(v)
}
fn settings(r: &[u8]) -> Result<Value> {
    let mut f = select(
        r,
        ORDER_KEY,
        "setting.chapter_order",
        &[("asc", "sort.asc"), ("desc", "sort.desc")],
        "asc",
    )?;
    f["kind"] = json!("select");
    Ok(json!({"settings":[f]}))
}
fn card(u: &str, title: &str) -> Result<Value> {
    let mut url = official(u)?;
    let id = slug(
        url.path()
            .strip_prefix("/polaris/titles/")
            .ok_or("invalid_request")?,
    )?
    .to_string();
    url.set_fragment(Some("koma-cover"));
    let mut m = item(&format!("polaris:{id}"), title, url.as_str());
    m["url"] = json!(format!("{BASE}/polaris/titles/{id}"));
    Ok(m)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    if p > 1000 {
        return Err("invalid_request");
    };
    let f = &v["args"]["filters"];
    let range = if search {
        f["range"].as_str().unwrap_or("all")
    } else if v["args"]["listingId"] == "latest" {
        "recent"
    } else {
        "all"
    };
    if !["all", "recent"].contains(&range) {
        return Err("invalid_request");
    };
    let q = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 256 {
        return Err("invalid_request");
    };
    if range == "recent" && p != 1 {
        return Ok(list_out(vec![], None));
    };
    // The label boundary is mandatory, including keyword searches. Other Kiraboshi labels are never emitted.
    let mut u = official(if range == "recent" {
        "/polaris"
    } else if q.is_empty() {
        "/titles"
    } else {
        "/search"
    })?;
    if range != "recent" {
        if q.is_empty() {
            u.query_pairs_mut().append_pair("label", "polaris");
        } else {
            u.query_pairs_mut().append_pair("word", q);
        }
    }
    let d = html(u.as_str())?;
    let mut xs = vec![];
    let mut seen = BTreeSet::new();
    for a in d.all("#titles-container a, .content-container .grid-group .w-auto a")? {
        let href = a.attr("href")?;
        let url = official(&href)?;
        if !url.path().starts_with("/polaris/titles/") {
            continue;
        };
        let n = a.require("img")?;
        let title = n.attr("alt")?;
        if title.is_empty() || !seen.insert(url.path().to_string()) {
            continue;
        };
        if !q.is_empty() && !title.to_lowercase().contains(&q.to_lowercase()) {
            continue;
        };
        xs.push(card(url.as_str(), &title)?);
    }
    // The official catalogue supplies the remaining titles in one finite API response.
    // No detail prefetching is done for cards; AVIF-only thumbnails resolve lazily to each work's official JPEG OGP.
    if range == "all" {
        if let Some(more) = d.one("#more_titles_button") {
            let read = more.attr("data-read-at")?;
            let mut api = official("/api/title-list")?;
            api.query_pairs_mut().append_pair("read_at", &read);
            if q.is_empty() {
                api.query_pairs_mut().append_pair("label", "polaris");
            } else {
                api.query_pairs_mut().append_pair("word", q);
            };
            let j: Value =
                serde_json::from_str(&http(api.as_str(), None)?).map_err(|_| "parse_error")?;
            for x in j["data"].as_array().ok_or("parse_error")? {
                let url = official(x["url"].as_str().ok_or("parse_error")?)?;
                if !url.path().starts_with("/polaris/titles/")
                    || !seen.insert(url.path().to_string())
                {
                    continue;
                };
                let title = x["name"].as_str().ok_or("parse_error")?;
                if !q.is_empty() && !title.to_lowercase().contains(&q.to_lowercase()) {
                    continue;
                }
                xs.push(card(url.as_str(), title)?);
            }
        }
    }
    let order = if search {
        f["order"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    match order {
        "title" => xs.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str())),
        "site" => {}
        _ => return Err("invalid_request"),
    };
    if range == "recent" {
        return Ok(list_out(xs, None));
    };
    let start = (p - 1).checked_mul(20).ok_or("invalid_request")?;
    let total = xs.len();
    let page = xs.into_iter().skip(start).take(20).collect();
    Ok(list_out(
        page,
        if start + 20 < total {
            Some(p + 1)
        } else {
            None
        },
    ))
}
fn cover(d: &Node) -> Result<String> {
    let u = official(&d.require("meta[property='og:image']")?.attr("content")?)?;
    if !u.path().starts_with("/storage/images/title/") || !u.path().ends_with(".jpg") {
        return Err("parse_error");
    };
    Ok(u.to_string())
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = mid(v)?;
    let url = format!("{BASE}/polaris/titles/{id}");
    let d = html(&url)?;
    let title = text(&d, "main h2");
    if title.is_empty() {
        return Err("not_found");
    };
    let mut m = item(&format!("polaris:{id}"), &title, &cover(&d)?);
    m["url"] = json!(url);
    m["description"] = json!(text(&d, "#plot + div"));
    let mut authors = BTreeSet::new();
    for a in d.all("a[href*='/authors/']")? {
        let t = a.text()?;
        if !t.trim().is_empty() {
            authors.insert(t.trim().to_string());
        }
    }
    m["authors"] = json!(authors);
    m["tags"] = json!(d
        .all("div.pt-5 a.button-gray")?
        .into_iter()
        .map(|n| n.text())
        .collect::<Result<Vec<_>>>()?);
    Ok(m)
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let id = mid(v)?;
    let d = html(&format!("{BASE}/polaris/titles/{id}"))?;
    let mut rows = vec![];
    let mut ids = BTreeSet::new();
    for n in d.all(".episodes-container .episode-item")? {
        if let Some(a) = n.one("a[href*='/pt/polaris/']") {
            let u = official(&a.attr("href")?)?;
            let parts = u.path().split('/').collect::<Vec<_>>();
            if parts.len() != 6 || parts[3] != id || parts[5] != "viewer" {
                return Err("parse_error");
            };
            let ep = slug(parts[4])?;
            if !ids.insert(ep.to_string()) {
                continue;
            };
            rows.push(C {
                id: format!("polaris-ch:{id}:{ep}"),
                title: text(&n, ".episode-item-left"),
                url: u.to_string(),
                count: None,
                order: 0,
                locked: false,
            });
        }
    }
    if rows.is_empty() {
        if let Some(a) = d.one(".header-side a.episode-read") {
            let u = official(&a.attr("href")?)?;
            let parts = u.path().split('/').collect::<Vec<_>>();
            let ep = parts.get(4).ok_or("parse_error")?;
            rows.push(C {
                id: format!("polaris-ch:{id}:{ep}"),
                title: text(&d, ".latest-episode-title"),
                url: u.to_string(),
                count: None,
                order: 0,
                locked: false,
            });
        }
    }
    rows.reverse();
    for (i, c) in rows.iter_mut().enumerate() {
        c.order = i
    }
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    };
    Ok((rows, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?
        .strip_prefix("polaris-ch:")
        .ok_or("invalid_request")?;
    let (work, ep) = id.split_once(':').ok_or("invalid_request")?;
    slug(work)?;
    if !ep.bytes().all(|b| b.is_ascii_digit()) || ep.is_empty() {
        return Err("invalid_request");
    };
    let url = format!("{BASE}/pt/polaris/{work}/{ep}/viewer");
    let d = html(&url)?;
    let mut out = vec![];
    for n in d.all("#content [data-ptimg]")? {
        let u = official(&port_support::absolute(&url, &n.attr("data-ptimg")?)?.to_string())?;
        if !u
            .path()
            .starts_with(&format!("/pt/polaris/{work}/{ep}/data/"))
            || !u.path().ends_with(".ptimg.json")
        {
            return Err("parse_error");
        };
        out.push(u.to_string());
    }
    if out.is_empty() {
        return Err("chapter_locked");
    };
    Ok(out)
}
fn image_request(v: &Value, r: &[u8]) -> Result<Value> {
    let mut u = official(args_id(v, "url")?)?;
    let headers = json!({"Referer":format!("{BASE}/"),"Accept":"image/jpeg,image/png,image/webp"});
    if u.fragment() == Some("koma-cover") {
        if !u.path().starts_with("/polaris/titles/") {
            return Err("invalid_request");
        };
        u.set_fragment(None);
        return Ok(json!({"url":cover(&html(u.as_str())?)?,"headers":headers}));
    }
    if u.path().starts_with("/pt/polaris/") && u.path().ends_with(".ptimg.json") {
        if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
            return Err("host_feature_required");
        };
        let j: Value = serde_json::from_str(&http(u.as_str(), None)?).map_err(|_| "parse_error")?;
        if j["ptimg-version"] != 1 {
            return Err("parse_error");
        };
        let views = j["views"]
            .as_array()
            .filter(|a| a.len() == 1)
            .ok_or("parse_error")?;
        let src = j["resources"]["i"]["src"].as_str().ok_or("parse_error")?;
        let image = official(port_support::absolute(u.as_str(), src)?.as_str())?;
        if image.path().rsplit_once('/').map(|x| x.0) != u.path().rsplit_once('/').map(|x| x.0)
            || !image.path().ends_with(".jpg")
        {
            return Err("parse_error");
        };
        let cfg=serde_json::to_string(&json!({"mode":"ptimg","width":views[0]["width"],"height":views[0]["height"],"coords":views[0]["coords"]})).map_err(|_|"parse_error")?;
        return Ok(
            json!({"url":image.as_str(),"headers":headers,"requiredImageDecode":{"kind":"wasm_image_v1","pixels":cfg}}),
        );
    }
    if u.fragment().is_some()
        || u.path().ends_with(".avif")
        || !u.path().starts_with("/storage/images/title/")
        || !u.path().ends_with(".jpg")
    {
        return Err("invalid_request");
    };
    Ok(json!({"url":u.as_str(),"headers":headers}))
}
