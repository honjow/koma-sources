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
    if u.scheme() != "https"
        || u.host_str() != Some("kirapo.jp")
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("invalid_request");
    };
    Ok(u)
}
fn mid(v: &Value) -> Result<&str> {
    slug(
        args_id(v, "mangaId")?
            .strip_prefix("meteor:")
            .ok_or("invalid_request")?,
    )
}
fn allowed_image_host(host: &str) -> bool {
    host == "kirapo.jp"
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut latest = listing(r, "latest", "listing.latest")?;
    latest["supportsPaging"] = json!(false);
    Ok(json!({"listings":[listing(r, "archive", "listing.archive")?, latest]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let all = label(r, "filter.all")?;
    let recent = label(r, "filter.recent")?;
    let original = label(r, "filter.original")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![
            port_support::select(
                "range",
                &label(r, "filter.range")?,
                "search",
                &[("", &all), ("recent", &recent)]
            ),
            port_support::select(
                "order",
                &label(r, "filter.order")?,
                "search",
                &[("", &original), ("reverse", &reverse)]
            ),
        ],
    ))
}

fn card(u: &str, title: &str) -> Result<Value> {
    let mut url = official(u)?;
    let id = slug(
        url.path()
            .strip_prefix("/meteor/titles/")
            .ok_or("invalid_request")?,
    )?
    .to_string();
    url.set_fragment(Some("koma-cover"));
    let mut m = item(&format!("meteor:{id}"), title, url.as_str());
    m["url"] = json!(format!("{BASE}/meteor/titles/{id}"));
    Ok(m)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    if p > 1000 {
        return Err("invalid_request");
    };
    let args = &v["args"];
    let recent = if search {
        port_support::filter(args, "range", &[("", ""), ("recent", "")])? == "recent"
    } else {
        args["listingId"] == "latest"
    };
    let reverse =
        search && port_support::filter(args, "order", &[("", ""), ("reverse", "")])? == "reverse";
    let q = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 256 {
        return Err("invalid_request");
    };
    if recent && p != 1 {
        return Ok(list_out(alloc::vec![], None));
    };
    // The label boundary is mandatory, including keyword searches. Other Kiraboshi labels are never emitted.
    let mut u = official(if recent {
        "/meteor"
    } else if q.is_empty() {
        "/titles"
    } else {
        "/search"
    })?;
    if !recent {
        if q.is_empty() {
            u.query_pairs_mut().append_pair("label", "meteor");
        } else {
            u.query_pairs_mut().append_pair("word", q);
        }
    }
    let d = Node::parse(&http(u.as_str())?)?;
    let mut xs = alloc::vec![];
    let mut seen = BTreeSet::new();
    for a in d.all("#titles-container a, .content-container .grid-group .w-auto a")? {
        let href = a.attr("href")?;
        let url = official(&href)?;
        if !url.path().starts_with("/meteor/titles/") {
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
    if !recent {
        if let Some(more) = d.one("#more_titles_button") {
            let read = more.attr("data-read-at")?;
            let mut api = official("/api/title-list")?;
            api.query_pairs_mut().append_pair("read_at", &read);
            if q.is_empty() {
                api.query_pairs_mut().append_pair("label", "meteor");
            } else {
                api.query_pairs_mut().append_pair("word", q);
            };
            let j: Value = serde_json::from_str(&http(api.as_str())?).map_err(|_| "parse_error")?;
            for x in j["data"].as_array().ok_or("parse_error")? {
                let url = official(x["url"].as_str().ok_or("parse_error")?)?;
                if !url.path().starts_with("/meteor/titles/")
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
    if reverse {
        xs.reverse();
    }
    if recent {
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
fn official_cover(d: &Node) -> Result<String> {
    let u = official(&d.require("meta[property='og:image']")?.attr("content")?)?;
    if !u.path().starts_with("/storage/images/title/") || !u.path().ends_with(".jpg") {
        return Err("parse_error");
    };
    Ok(u.to_string())
}
fn details(v: &Value) -> Result<Value> {
    let id = mid(v)?;
    let url = format!("{BASE}/meteor/titles/{id}");
    let d = Node::parse(&http(&url)?)?;
    let title = text(&d, "main h2");
    if title.is_empty() {
        return Err("not_found");
    };
    let mut m = item(&format!("meteor:{id}"), &title, &official_cover(&d)?);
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
fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = mid(v)?;
    let d = Node::parse(&http(&format!("{BASE}/meteor/titles/{id}"))?)?;
    let mut rows = alloc::vec![];
    let mut ids = BTreeSet::new();
    for n in d.all(".episodes-container .episode-item")? {
        if let Some(a) = n.one("a[href*='/pt/meteor/']") {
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
                id: format!("meteor-ch:{id}:{ep}"),
                title: text(&n, ".episode-item-left"),
                url: u.to_string(),
                count: None,
                order: 0,
            });
        }
    }
    if rows.is_empty() {
        if let Some(a) = d.one(".header-side a.episode-read") {
            let u = official(&a.attr("href")?)?;
            let parts = u.path().split('/').collect::<Vec<_>>();
            if parts.len() != 6 || parts[3] != id || parts[5] != "viewer" {
                return Err("parse_error");
            }
            let ep = slug(parts[4])?;
            rows.push(C {
                id: format!("meteor-ch:{id}:{ep}"),
                title: text(&d, ".latest-episode-title"),
                url: u.to_string(),
                count: None,
                order: 0,
            });
        }
    }
    rows.reverse();
    for (i, c) in rows.iter_mut().enumerate() {
        c.order = i
    }
    Ok(rows)
}
fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix("meteor-ch:")
        .ok_or("invalid_request")?;
    let (work, ep) = id.split_once(':').ok_or("invalid_request")?;
    slug(work)?;
    if !ep.bytes().all(|b| b.is_ascii_digit()) || ep.is_empty() {
        return Err("invalid_request");
    };
    let url = format!("{BASE}/pt/meteor/{work}/{ep}/viewer");
    let d = Node::parse(&http(&url)?)?;
    let mut out = alloc::vec![];
    for n in d.all("#content [data-ptimg]")? {
        let u = official(&port_support::absolute(&url, &n.attr("data-ptimg")?)?.to_string())?;
        if !u
            .path()
            .starts_with(&format!("/pt/meteor/{work}/{ep}/data/"))
            || !u.path().ends_with(".ptimg.json")
        {
            return Err("parse_error");
        };
        let n = out.len();
        out.push(page_value(chapter, &n.to_string(), n, u.as_str()));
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
        if !u.path().starts_with("/meteor/titles/") {
            return Err("invalid_request");
        };
        u.set_fragment(None);
        return Ok(
            json!({"url":official_cover(&Node::parse(&http(u.as_str())?)?)?,"headers":headers}),
        );
    }
    if u.path().starts_with("/pt/meteor/") && u.path().ends_with(".ptimg.json") {
        if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
            return Err("host_feature_required");
        };
        let j: Value = serde_json::from_str(&http(u.as_str())?).map_err(|_| "parse_error")?;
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
