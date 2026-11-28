fn slug(raw: &str) -> Result<String> {
    let raw = raw.split('#').next().ok_or("invalid_request")?;
    if raw == "."
        || raw == ".."
        || raw.is_empty()
        || raw.len() > 250
        || !raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._()'!,".contains(c))
    {
        return Err("invalid_request");
    }
    Ok(raw.into())
}
fn provider_id(raw: &str, name: &str) -> Result<String> {
    // Current first-party SSR uses scalar id/slug objects. Read these literals,
    // never execute the page's JavaScript. IDs retain Mihon's slug#databaseId.
    let quoted = serde_json::to_string(name).map_err(|_| "parse_error")?;
    let needle = format!("slug:{quoted}");
    let mut offset = 0;
    while let Some(found) = raw[offset..].find(&needle) {
        let end = offset + found;
        offset = end + needle.len();
        let Some(start) = raw[..end].rfind("{id:") else {
            continue;
        };
        if end - start > 3000 {
            continue;
        }
        let Some(id) = raw[start + 4..].split(',').next() else {
            continue;
        };
        if id.parse::<u64>().ok().is_some_and(|n| n > 0) {
            return Ok(id.into());
        }
    }
    Err("parse_error")
}
fn acceptable(s: &str) -> bool {
    let t = s.to_lowercase();
    ![
        "hentai",
        "smut",
        "erotica",
        "pornographic",
        "adult only",
        "novel",
    ]
    .iter()
    .any(|w| t.contains(w))
}
fn image_request(raw: &str) -> Result<String> {
    let u = Url::parse(raw).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !matches!(
            u.host_str(),
            Some("storage.hivetoon.com" | "hivetoons.org" | "page-images.kakaoentcdn.com")
        )
        || u.path().to_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    }
    Ok(u.into())
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let p = pg(v)?;
    let order = if search {
        port_support::filter(a, "order", &[("popular", ""), ("latest_chapters", "")])?
    } else if a["listingId"].as_str() == Some("latest") {
        "latest_chapters"
    } else {
        "popular"
    };
    let mut u = Url::parse(&format!("{BASE}/series")).map_err(|_| "internal_error")?;
    u.query_pairs_mut()
        .append_pair("page", &p.to_string())
        .append_pair("sortBy", if order.is_empty() { "popular" } else { order });
    if search {
        u.query_pairs_mut()
            .append_pair("searchTerm", a["query"].as_str().unwrap_or("").trim());
        for (key, opts) in [
            (
                "genres",
                &[
                    ("", ""),
                    ("2", ""),
                    ("3", ""),
                    ("4", ""),
                    ("5", ""),
                    ("14", ""),
                ][..],
            ),
            (
                "seriesStatus",
                &[("", ""), ("ONGOING", ""), ("COMPLETED", "")][..],
            ),
        ] {
            let val = port_support::filter(a, key, opts)?;
            if !val.is_empty() {
                u.query_pairs_mut().append_pair(key, val);
            }
        }
    }
    let raw = http(u.as_str(), None)?;
    let d = Node::parse(&raw)?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for a in d.all("a[title][href^='/series/']")? {
        let url = port_support::absolute(BASE, &a.attr("href")?)?;
        let path = url.path().trim_matches('/');
        let Some(s) = path.strip_prefix("series/") else {
            continue;
        };
        if s.contains('/') || !seen.insert(s.to_string()) {
            continue;
        }
        let title = a.attr("title")?;
        if a.all("span")?.iter().any(|n| {
            n.text()
                .is_ok_and(|s| s.trim().eq_ignore_ascii_case("novel"))
        }) {
            continue;
        }
        if !acceptable(&title) {
            continue;
        }
        let Some(img) = a.one("img[src]") else {
            continue;
        };
        let cover = img.attr("src")?;
        if cover.contains("nocover") || cover.ends_with(".avif") {
            continue;
        }
        let id = provider_id(&raw, s)?;
        let mut x = item(&format!("{s}#{id}"), &title, &image_request(&cover)?);
        x["url"] = json!(url.as_str());
        rows.push(x);
    }
    let mut next = false;
    for a in d.all("a[href*='page=']")? {
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        if u.query_pairs()
            .any(|(k, v)| k == "page" && v.parse::<usize>().ok().is_some_and(|n| n > p))
        {
            next = true;
        }
    }
    Ok(list_out(rows, next.then_some(p + 1)))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        alloc::vec![
            select(
                r,
                "order",
                "filter.order",
                &[
                    ("popular", "filter.popular"),
                    ("latest_chapters", "filter.latest")
                ],
                "popular"
            )?,
            select(
                r,
                "genres",
                "filter.genre",
                &[
                    ("", "filter.any"),
                    ("2", "filter.drama"),
                    ("3", "filter.fantasy"),
                    ("4", "filter.shounen"),
                    ("5", "filter.action"),
                    ("14", "filter.murim")
                ],
                ""
            )?,
            select(
                r,
                "seriesStatus",
                "filter.status",
                &[
                    ("", "filter.any"),
                    ("ONGOING", "filter.ongoing"),
                    ("COMPLETED", "filter.completed")
                ],
                ""
            )?
        ],
    )
}
fn document(id: &str) -> Result<(String, Node, String)> {
    let s = slug(id)?;
    let raw = http(&format!("{BASE}/series/{s}"), None)?;
    let d = Node::parse(&raw)?;
    Ok((raw, d, s))
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let (raw, d, s) = document(args_id(v, "mangaId")?)?;
    let title = d.require("h1")?.text()?;
    let desc = d.require("[itemprop=description]")?.text()?;
    let tags = d
        .all("[itemprop=genre]")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?;
    if !acceptable(&format!("{title} {desc} {}", tags.join(" "))) {
        return Err("forbidden");
    }
    let cover = d.require("img[alt^='Cover of']")?.attr("src")?;
    let mut x = item(
        &format!("{s}#{}", provider_id(&raw, &s)?),
        &title,
        &image_request(&cover)?,
    );
    let mut authors = Vec::new();
    let mut status = "unknown";
    for row in d.all("dl > div")? {
        let Some(dt) = row.one("dt") else { continue };
        let Some(dd) = row.one("dd") else { continue };
        match dt.text()?.trim() {
            "Author" => authors.extend(
                dd.text()?
                    .replace("[add, ]", ",")
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(String::from),
            ),
            "Status" => {
                let val = dd.text()?;
                status = match val.trim() {
                    "ONGOING" => "ongoing",
                    "COMPLETED" => "completed",
                    "HIATUS" => "hiatus",
                    _ => "unknown",
                };
            }
            _ => {}
        }
    }
    x["authors"] = json!(authors);
    x["status"] = json!(status);
    x["description"] = json!(desc);
    x["tags"] = json!(tags);
    x["url"] = json!(format!("{BASE}/series/{s}"));
    Ok(x)
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let (raw, _d, s) = document(args_id(v, "mangaId")?)?;
    // Only 25 chapter cards are rendered initially. The same SSR document
    // carries all 108 scalar chapter records in provider order. Parse that
    // complete metadata table instead of returning the visible DOM slice.
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut offset = 0;
    while let Some(found) = raw[offset..].find("{id:") {
        let start = offset + found + 4;
        offset = start;
        let Some((id, rest)) = raw[start..].split_once(',') else {
            break;
        };
        if !id.parse::<u64>().ok().is_some_and(|n| n > 0) {
            continue;
        }
        let Some(rest) = rest.strip_prefix("slug:") else {
            continue;
        };
        let Some(Ok(Value::String(cslug))) = serde_json::Deserializer::from_str(rest)
            .into_iter::<Value>()
            .next()
        else {
            continue;
        };
        if !cslug.starts_with("chapter-") || cslug.contains('/') || !seen.insert(id.to_string()) {
            continue;
        }
        // A chapter's title/number are scalar fields immediately after slug;
        // no evaluation of devalue references, callbacks or site scripts.
        let tail = rest
            .get(
                serde_json::to_string(&cslug)
                    .map_err(|_| "parse_error")?
                    .len()..,
            )
            .ok_or("parse_error")?;
        let number = tail
            .strip_prefix(",number:")
            .and_then(|s| s.split(',').next())
            .unwrap_or_else(|| cslug.trim_start_matches("chapter-"));
        let mut title = label(r, "chapter.number")?.replace("{number}", number);
        if let Some(t) = tail
            .strip_prefix(",number:")
            .and_then(|s| s.split_once(",title:"))
            .and_then(|(_, s)| {
                serde_json::Deserializer::from_str(s)
                    .into_iter::<Value>()
                    .next()
            })
            .and_then(|x| x.ok())
            .and_then(|x| x.as_str().map(String::from))
            .filter(|s| !s.trim().is_empty())
        {
            title.push_str(" — ");
            title.push_str(t.trim());
        }
        out.push(C {
            id: format!("{s}/{cslug}#{id}"),
            title,
            url: format!("{BASE}/series/{s}/{cslug}"),
            count: None,
            order: 0,
        });
    }
    let n = out.len();
    for (i, c) in out.iter_mut().enumerate() {
        c.order = n - i - 1;
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?;
    let path = id.split('#').next().ok_or("invalid_request")?;
    let (s, c) = path.split_once('/').ok_or("invalid_request")?;
    slug(s)?;
    slug(c)?;
    if let Some(mid) = v["args"]["mangaId"].as_str() {
        if slug(mid)? != s {
            return Err("invalid_request");
        }
    }
    let raw = http(&format!("{BASE}/series/{path}"), None)?;
    let d = Node::parse(&raw)?;
    let mut xs = Vec::new();
    for img in d.all("img[alt*=' Page '][src]")? {
        xs.push(image_request(&img.attr("src")?)?);
    }
    if xs.is_empty() {
        return Err(
            if raw.contains("isLocked:!0")
                || raw.contains("Unlock")
                || raw.contains("isAccessible:!1")
            {
                "chapter_locked"
            } else {
                "chapter_unavailable"
            },
        );
    }
    Ok(xs)
}
