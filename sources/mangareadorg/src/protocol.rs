fn excluded(s: &str) -> bool {
    let s = s.to_lowercase();
    [
        "hentai",
        "smut",
        "erotica",
        "pornographic",
        "adult only",
        "ecchi",
        "doujinshi",
        "harem",
        "mature",
        "novel",
    ]
    .iter()
    .any(|w| s.contains(w))
}
fn work_id(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 300
        || !s
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err("invalid_request");
    }
    Ok(s)
}
fn url(u: &str) -> Result<Url> {
    let u = Url::parse(u.trim()).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !matches!(u.host_str(), Some("www.mangaread.org" | "mangaread.org"))
    {
        return Err("invalid_request");
    }
    Ok(u)
}
fn image_request(raw: &str) -> Result<String> {
    let u = url(raw)?;
    if u.path().to_lowercase().ends_with(".avif") || !u.path().starts_with("/wp-content/") {
        return Err("invalid_request");
    }
    Ok(u.into())
}
fn ajax(v: &Value, search: bool) -> Result<Node> {
    let a = &v["args"];
    let p = pg(v)?;
    let order = if search {
        port_support::filter(
            a,
            "order",
            &[("views", ""), ("latest", ""), ("alphabet", "")],
        )?
    } else if a["listingId"].as_str() == Some("latest") {
        "latest"
    } else {
        "views"
    };
    let order = if order.is_empty() { "views" } else { order };
    let mut form = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in [
        ("action", "madara_load_more"),
        ("template", "madara-core/content/content-archive"),
        ("vars[paged]", "1"),
        ("vars[template]", "archive"),
        ("vars[posts_per_page]", "12"),
        ("vars[post_type]", "wp-manga"),
        ("vars[post_status]", "publish"),
        ("vars[manga_archives_item_layout]", "big_thumbnail"),
        ("vars[meta_query][1][key]", "manga_adult_content"),
        ("vars[meta_query][1][value]", "yes"),
        ("vars[meta_query][1][compare]", "!="),
        ("vars[tax_query][0][taxonomy]", "wp-manga-genre"),
        ("vars[tax_query][0][field]", "slug"),
        ("vars[tax_query][0][operator]", "NOT IN"),
    ] {
        form.append_pair(k, v);
    }
    for (i, g) in [
        "smut",
        "ecchi",
        "hentai",
        "mature",
        "adult",
        "doujinshi",
        "harem",
    ]
    .iter()
    .enumerate()
    {
        form.append_pair(&format!("vars[tax_query][0][terms][{i}]"), g);
    }
    // Older graphic posts can lack the chapter-type meta. Keep those, exclude
    // explicitly text-only novel posts; do not require a missing legacy key.
    form.append_pair("vars[meta_query][format][relation]", "OR");
    for (i, compare) in [(0, "NOT EXISTS"), (1, "!=")] {
        form.append_pair(
            &format!("vars[meta_query][format][{i}][key]"),
            "_wp_manga_chapter_type",
        )
        .append_pair(&format!("vars[meta_query][format][{i}][compare]"), compare);
    }
    form.append_pair("vars[meta_query][format][1][value]", "text");
    form.append_pair("page", &(p - 1).to_string());
    if order == "alphabet" {
        form.append_pair("vars[orderby]", "post_title")
            .append_pair("vars[order]", "ASC");
    } else {
        form.append_pair("vars[orderby]", "meta_value_num")
            .append_pair(
                "vars[meta_key]",
                if order == "latest" {
                    "_latest_update"
                } else {
                    "_wp_manga_views"
                },
            )
            .append_pair("vars[order]", "DESC");
    }
    if search {
        let q = a["query"].as_str().unwrap_or("").trim();
        if !q.is_empty() {
            form.append_pair("vars[s]", q);
        }
        let status = port_support::filter(a, "status", &[("", ""), ("on-going", ""), ("end", "")])?;
        if !status.is_empty() {
            form.append_pair("vars[meta_query][2][key]", "_wp_manga_status")
                .append_pair("vars[meta_query][2][value]", status);
        }
        let genre = port_support::filter(
            a,
            "genre",
            &[
                ("", ""),
                ("action", ""),
                ("adventure", ""),
                ("fantasy", ""),
                ("comedy", ""),
                ("romance", ""),
                ("sci-fi", ""),
                ("shounen", ""),
            ],
        )?;
        if !genre.is_empty() {
            form.append_pair("vars[tax_query][1][taxonomy]", "wp-manga-genre")
                .append_pair("vars[tax_query][1][field]", "slug")
                .append_pair("vars[tax_query][1][terms][0]", genre);
        }
    }
    let body = form.finish();
    let raw = port_support::request(
        &format!("{BASE}/wp-admin/admin-ajax.php"),
        "POST",
        json!({"Accept":"text/html","Content-Type":"application/x-www-form-urlencoded; charset=UTF-8","Referer":format!("{BASE}/"),"X-Requested-With":"XMLHttpRequest"}),
        Some(&body),
    )?;
    Node::parse(&raw)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    let d = ajax(v, search)?;
    let cards = d.all(".page-item-detail")?;
    let count = cards.len();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for c in cards {
        let a = c.require(".post-title a")?;
        let title = a.text()?;
        if excluded(&title) {
            continue;
        }
        let u = url(&a.attr("href")?)?;
        let mid = u
            .path()
            .trim_matches('/')
            .strip_prefix("manga/")
            .ok_or("parse_error")?;
        work_id(mid)?;
        if !seen.insert(mid.to_string()) {
            continue;
        }
        let img = c.require(".item-thumb img")?;
        let cover = img
            .attr("data-src")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(img.attr("src")?);
        if cover.contains(".avif") {
            continue;
        }
        let mut x = item(mid, &title, &image_request(&cover)?);
        x["url"] = json!(u.as_str());
        out.push(x);
    }
    Ok(list_out(out, (count == 12).then_some(p + 1)))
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
                    ("views", "filter.popular"),
                    ("latest", "filter.latest"),
                    ("alphabet", "filter.az")
                ],
                "views"
            )?,
            select(
                r,
                "status",
                "filter.status",
                &[
                    ("", "filter.any"),
                    ("on-going", "filter.ongoing"),
                    ("end", "filter.completed")
                ],
                ""
            )?,
            select(
                r,
                "genre",
                "filter.genre",
                &[
                    ("", "filter.any"),
                    ("action", "filter.action"),
                    ("adventure", "filter.adventure"),
                    ("fantasy", "filter.fantasy"),
                    ("comedy", "filter.comedy"),
                    ("romance", "filter.romance"),
                    ("sci-fi", "filter.scifi"),
                    ("shounen", "filter.shounen")
                ],
                ""
            )?
        ],
    )
}
fn work(mid: &str) -> Result<Node> {
    work_id(mid)?;
    let d = html(&format!("{BASE}/manga/{mid}/"))?;
    let title = d.require(".post-title h1")?.text()?;
    let tags = d
        .all(".genres-content a")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?;
    if excluded(&format!("{title} {}", tags.join(" "))) || d.one(".adult-content-warning").is_some()
    {
        return Err("forbidden");
    }
    for row in d.all(".post-content_item")? {
        let name = row
            .one(".summary-heading")
            .map(|x| x.text())
            .transpose()?
            .unwrap_or_default();
        if name.trim() == "Type"
            && row
                .require(".summary-content")?
                .text()?
                .to_lowercase()
                .contains("novel")
        {
            return Err("forbidden");
        }
    }
    Ok(d)
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = args_id(v, "mangaId")?;
    let d = work(mid)?;
    let title = d.require(".post-title h1")?.text()?;
    let img = d.require(".summary_image img")?;
    let cover = img
        .attr("data-src")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(img.attr("src")?);
    let mut x = item(mid, &title, &image_request(&cover)?);
    x["url"] = json!(format!("{BASE}/manga/{mid}/"));
    x["authors"] = json!(d
        .all(".author-content a")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?);
    x["artists"] = json!(d
        .all(".artist-content a")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?);
    x["tags"] = json!(d
        .all(".genres-content a")?
        .iter()
        .map(Node::text)
        .collect::<Result<Vec<_>>>()?);
    x["description"] = json!(d.require(".summary__content")?.text()?);
    let mut status = "unknown";
    for row in d.all(".post-content_item")? {
        if row
            .one(".summary-heading")
            .map(|x| x.text())
            .transpose()?
            .is_some_and(|s| s.trim() == "Status")
        {
            status = match row.require(".summary-content")?.text()?.trim() {
                "OnGoing" | "Ongoing" => "ongoing",
                "Completed" => "completed",
                "On Hold" => "hiatus",
                _ => "unknown",
            };
        }
    }
    x["status"] = json!(status);
    Ok(x)
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let mut d = work(mid)?;
    if d.all(".wp-manga-chapter a")?.is_empty() {
        d = Node::parse(&port_support::request(
            &format!("{BASE}/manga/{mid}/ajax/chapters/"),
            "POST",
            json!({"Referer":format!("{BASE}/")}),
            Some(""),
        )?)?;
    }
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for a in d.all(".wp-manga-chapter a")? {
        let u = url(&a.attr("href")?)?;
        let id = u
            .path()
            .trim_matches('/')
            .strip_prefix("manga/")
            .ok_or("parse_error")?;
        if !id.starts_with(&format!("{mid}/")) || !seen.insert(id.to_string()) {
            continue;
        }
        rows.push(C {
            id: id.into(),
            title: {
                let t = a.text()?;
                if t.trim().is_empty() {
                    label(r, "chapter.untitled")?
                } else {
                    t
                }
            },
            url: u.into(),
            count: None,
            order: 0,
        });
    }
    let n = rows.len();
    for (i, c) in rows.iter_mut().enumerate() {
        c.order = n - i - 1;
    }
    Ok((rows, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?;
    let (mid, cid) = id.split_once('/').ok_or("invalid_request")?;
    work_id(mid)?;
    work_id(cid)?;
    if let Some(other) = v["args"]["mangaId"].as_str() {
        if other != mid {
            return Err("invalid_request");
        }
    }
    work(mid)?;
    let d = html(&format!("{BASE}/manga/{id}/"))?;
    let mut xs = Vec::new();
    for img in d.all(".reading-content img")? {
        let raw = img
            .attr("data-src")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(img.attr("src")?);
        let u = image_request(&raw)?;
        if ![".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|ext| url(&u).is_ok_and(|u| u.path().to_lowercase().ends_with(ext)))
        {
            return Err("chapter_unavailable");
        }
        xs.push(u);
    }
    if xs.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(xs)
}
