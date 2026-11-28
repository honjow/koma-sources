fn safe(s: &str) -> bool {
    ![
        "エロ",
        "ドスケベ",
        "セフレ",
        "淫ら",
        "エッチ",
        "18禁",
        "成人向け",
    ]
    .iter()
    .any(|w| s.contains(w))
}
fn work_id(raw: &str) -> Result<String> {
    let u = port_support::absolute(BASE, raw)?;
    if u.host_str() != Some("yawaspi.com") || u.scheme() != "https" || u.query().is_some() {
        return Err("invalid_request");
    };
    let p = u.path().trim_matches('/').trim_end_matches("/index.html");
    if p.is_empty()
        || !p
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
    {
        return Err("invalid_request");
    };
    Ok(p.into())
}
fn catalog(kind: &str) -> Result<Vec<Value>> {
    let path = match kind {
        "series" => "/series/",
        "completion" => "/completion/",
        "shortstory" => "/shortstory/",
        _ => return Err("invalid_request"),
    };
    let d = html(&format!("{BASE}{path}"))?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let selector = match kind {
        "series" => "article.work .work__inner li",
        "completion" => "article.oldwork .oldwork__inner li",
        _ => "article.single .single__inner li",
    };
    for card in d.all(selector)? {
        if !safe(&card.text()?) {
            continue;
        };
        let Some(a) = card.one("a[href]") else {
            continue;
        };
        let Some(img) = a.one("img[alt]") else {
            continue;
        };
        let id = work_id(&a.attr("href")?)?;
        if !seen.insert(id.clone()) {
            continue;
        };
        let title = img.attr("alt")?;
        let title = if title.trim().is_empty() {
            card.require("dt strong")?.text()?
        } else {
            title
        };
        let mut x = item(&id, &title, &abs(&img.attr("src")?)?);
        x["url"] = json!(format!("{BASE}/{id}/index.html"));
        x["status"] = json!(if kind == "series" {
            "ongoing"
        } else {
            "completed"
        });
        x["tags"] = json!([
            "小学館",
            "やわらかスピリッツ",
            match kind {
                "series" => "連載中",
                "completion" => "過去の作品",
                _ => "読み切り",
            }
        ]);
        out.push(x);
    }
    Ok(out)
}
fn find_work(id: &str) -> Result<Value> {
    work_id(&format!("/{id}"))?;
    for kind in ["series", "completion", "shortstory"] {
        if let Some(x) = catalog(kind)?
            .into_iter()
            .find(|x| x["id"].as_str() == Some(id))
        {
            return Ok(x);
        }
    }
    Err("not_found")
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let n = pg(v)?;
    let a = &v["args"];
    let cat = if search {
        port_support::filter(
            a,
            "category",
            &[("series", ""), ("completion", ""), ("shortstory", "")],
        )?
    } else {
        "series"
    };
    let cat = if cat.is_empty() { "series" } else { cat };
    let mut rows = catalog(cat)?;
    if !search && a["listingId"].as_str() == Some("latest") {
        let d = html(BASE)?;
        let mut ordered = Vec::new();
        let mut seen = BTreeSet::new();
        for a in d.all("section.newrelease__info li a")? {
            let id = work_id(&a.attr("href")?)?;
            if seen.insert(id.clone()) {
                if let Some(x) = rows.iter().find(|x| x["id"].as_str() == Some(&id)) {
                    ordered.push(x.clone())
                }
            }
        }
        rows = ordered;
    }
    if search {
        let q = a["query"].as_str().unwrap_or("").trim().to_lowercase();
        rows.retain(|x| {
            x["title"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains(&q)
        });
    }
    let more = n * 12 < rows.len();
    Ok(list_out(
        rows.into_iter().skip((n - 1) * 12).take(12).collect(),
        more.then_some(n + 1),
    ))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        alloc::vec![select(
            r,
            "category",
            "filter.category",
            &[
                ("series", "filter.serialized"),
                ("completion", "filter.archive"),
                ("shortstory", "filter.oneshot")
            ],
            "series"
        )?],
    )
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let mut x = find_work(id)?;
    let d = html(&format!("{BASE}/{id}/index.html"))?;
    let title = d.require(".page__header h2")?.text()?;
    let description = d
        .one(".page__message")
        .map(|n| n.text())
        .transpose()?
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            d.one("meta[name=description]")
                .and_then(|n| n.attr("content").ok())
        })
        .unwrap_or_default();
    if !safe(&format!("{title} {description}")) {
        return Err("forbidden");
    };
    let author = d
        .one(".page__header strong")
        .or_else(|| d.one(".page__header p"))
        .map(|n| n.text())
        .transpose()?
        .unwrap_or_default();
    x["authors"] = json!(author
        .split('／')
        .map(|s| s
            .trim()
            .trim_start_matches("原作/")
            .trim_start_matches("作画/")
            .trim_start_matches("漫画/")
            .trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>());
    x["title"] = json!(title);
    x["description"] = json!(description);
    Ok(x)
}
fn chapters(v: &Value, _r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    find_work(mid)?;
    let d = html(&format!("{BASE}/{mid}/index.html"))?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for a in d.all(".page__read .inner__content li a")? {
        let u = port_support::absolute(&format!("{BASE}/{mid}/"), &a.attr("href")?)?;
        if u.host_str() != Some("yawaspi.com")
            || !u.path().starts_with(&format!("/{mid}/comic/"))
            || !u.path().ends_with(".html")
        {
            continue;
        };
        let id = u.path().to_string();
        if !seen.insert(id.clone()) {
            continue;
        };
        let title = a
            .one("dt")
            .map(|n| n.text())
            .transpose()?
            .unwrap_or(a.text()?);
        out.push(C {
            id,
            title,
            url: u.into(),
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
    let mid = args_id(v, "mangaId")?;
    find_work(mid)?;
    let u = port_support::absolute(BASE, args_id(v, "chapterId")?)?;
    if u.scheme() != "https"
        || u.host_str() != Some("yawaspi.com")
        || u.query().is_some()
        || !u.path().starts_with(&format!("/{mid}/comic/"))
        || !u.path().ends_with(".html")
    {
        return Err("invalid_request");
    };
    let d = html(u.as_str())?;
    // This one chapter document already contains the full ordered page table.
    // Never follow next-page links or download body images during entry.
    d.all(".page__detail__vertical ul li img")?
        .into_iter()
        .map(|n| image_request(&abs(&n.attr("src")?)?))
        .collect()
}
fn image_request(raw: &str) -> Result<String> {
    let u = Url::parse(raw).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || !matches!(u.host_str(), Some("cdn.yawaspi.com" | "yawaspi.com"))
        || ![".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|e| u.path().to_lowercase().ends_with(e))
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
