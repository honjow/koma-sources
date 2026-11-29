const GENRES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("1", "genre.action"),
    ("2", "genre.fantasy"),
    ("3", "genre.school"),
    ("4", "genre.romance"),
    ("6", "genre.comedy"),
    ("7", "genre.mystery"),
    ("8", "genre.other"),
];
fn safe(s: &str) -> bool {
    let s = s.to_lowercase();
    !["18禁", "r18", "r-18", "成人向け", "エロ", "官能", "nsfw"]
        .iter()
        .any(|x| s.contains(x))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(r, vec![select(r, "genre", "filter.genre", GENRES, "")?])
}
fn settings(_: &[u8]) -> Result<Value> {
    Ok(json!({"settings":[]}))
}
fn work_id(h: &str) -> Result<String> {
    let u = port_support::absolute(BASE, h)?;
    let s = u
        .path()
        .strip_prefix("/series/")
        .ok_or("parse_error")?
        .split('/')
        .next()
        .ok_or("parse_error")?;
    ident(s)?;
    Ok(s.to_string())
}
fn card(n: &Node) -> Result<Option<Value>> {
    let a = n.require("a")?;
    let t = n.require(".series-title")?.text()?;
    if !safe(&t) {
        return Ok(None);
    };
    let id = work_id(&a.attr("href")?)?;
    let img = n.require(".cover-image")?;
    let mut m = item(&id, &t, &image_request(&abs(&img.attr("src")?)?)?);
    if let Some(x) = n.one(".series-description") {
        m["description"] = json!(x.text()?)
    }
    Ok(Some(m))
}
fn genre_matches(genre: &str, tags: &[String]) -> bool {
    let needle = match genre {
        "1" => "バトル",
        "2" => "ファンタジー",
        "3" => "学園",
        "4" => "ラブコメ",
        "6" => "ギャグ",
        "7" => "ホラー",
        "8" => "その他",
        _ => return true,
    };
    tags.iter().any(|x| x.contains(needle))
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let q = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let genre = if search {
        port_support::filter(&v["args"], "genre", GENRES)?
    } else {
        ""
    };
    let mut u = Url::parse(BASE).map_err(|_| "invalid_request")?;
    let latest = !search && v["args"]["listingId"].as_str() == Some("latest");
    let selector = if !q.is_empty() {
        u.set_path("/search");
        u.query_pairs_mut().append_pair("query", q);
        "#search-series section.series-contents"
    } else if latest {
        u.set_path("/categories/general/recent");
        u.query_pairs_mut().append_pair("page", &p.to_string());
        "section.series-contents"
    } else if !genre.is_empty() {
        u.set_path("/api/media/series_list");
        u.query_pairs_mut()
            .append_pair("type", "popular")
            .append_pair("category", genre);
        "section.series-contents"
    } else {
        u.set_path("/categories/general/popular");
        "section.series-contents"
    };
    // Popular is the site's body-discoverable showcase, NOT a fabricated paged feed.
    // Further API cursors exist only in response headers unavailable in production 1.5.5.
    if !latest && p > 1 {
        return Ok(list_out(Vec::new(), None));
    }
    let doc = html(u.as_str())?;
    let mut xs = Vec::new();
    let mut seen = BTreeSet::new();
    for n in doc.all(selector)? {
        if let Some(m) = card(&n)? {
            if seen.insert(m["id"].as_str().unwrap_or("").to_string()) {
                if !q.is_empty() && !genre.is_empty() {
                    let d = details(&json!({"args":{"mangaId":m["id"]}}), &[])?;
                    let tags = d["tags"]
                        .as_array()
                        .ok_or("parse_error")?
                        .iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect::<Vec<_>>();
                    if !genre_matches(genre, &tags) {
                        continue;
                    }
                }
                xs.push(m)
            }
        }
    }
    Ok(list_out(
        xs,
        if latest {
            doc.one(".button-next").map(|_| p + 1)
        } else {
            None
        },
    ))
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = ident(args_id(v, "mangaId")?)?;
    let u = format!("{BASE}/series/{id}");
    let doc = html(&u)?;
    let t = doc.require(".series-title")?.text()?;
    if !safe(&t) {
        return Err("permission_denied");
    };
    let mut m = item(
        id,
        &t,
        &image_request(&abs(&doc.require(".cover-image")?.attr("src")?)?)?,
    );
    m["url"] = json!(u);
    m["authors"] = json!([doc.require(".user-name")?.text()?.trim_end_matches(" 作")]);
    m["description"] = json!(doc
        .one(".series-description")
        .and_then(|n| n.text().ok())
        .unwrap_or_default());
    let tags = doc
        .all(".series-category")?
        .into_iter()
        .filter_map(|n| n.text().ok())
        .collect::<Vec<_>>();
    if !safe(&tags.join(" ")) {
        return Err("permission_denied");
    };
    m["tags"] = json!(tags);
    Ok(m)
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let id = ident(args_id(v, "mangaId")?)?;
    let doc = html(&format!("{BASE}/series/{id}"))?;
    let mut cs = Vec::new();
    let mut seen = BTreeSet::new();
    for n in doc.all("#episode-list > li")? {
        let Some(a) = n.one("a.episode-content") else {
            continue;
        };
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let path = u.path().strip_prefix("/series/").ok_or("parse_error")?;
        let (w, e) = path.split_once('/').ok_or("parse_error")?;
        if w != id {
            return Err("parse_error");
        };
        ident(e)?;
        if seen.insert(path.to_string()) {
            cs.push(C {
                id: path.to_string(),
                title: n.require(".episode-title")?.text()?,
                url: u.to_string(),
                count: None,
                order: 0,
                locked: false,
            })
        }
    }
    cs.reverse();
    // The website is oldest-first; Mihon returns newest-first. Keep that display
    // sequence, while Koma's canonical readingOrder must still begin at zero
    // for the oldest episode so next-chapter navigation moves forward.
    let total = cs.len();
    for (i, c) in cs.iter_mut().enumerate() {
        c.order = total - 1 - i
    }
    Ok((cs, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?;
    let (w, e) = id.split_once('/').ok_or("invalid_request")?;
    ident(w)?;
    ident(e)?;
    let doc = html(&format!("{BASE}/series/{w}/{e}"))?;
    doc.all(".js-page-image")?
        .iter()
        .map(|n| image_request(&abs(&n.attr("src")?)?))
        .collect()
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    let h = u.host_str().ok_or("invalid_request")?;
    if u.scheme() != "https"
        || !matches!(
            h,
            "cdn.rookie.shonenjump.com"
                | "cdn-img.rookie.shonenjump.com"
                | "cdn-scissors.gigaviewer.com"
        )
    {
        return Err("invalid_request");
    };
    Ok(u.to_string())
}

fn ident(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 100
        || !s
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        Err("invalid_request")
    } else {
        Ok(s)
    }
}
