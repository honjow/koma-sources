// First-party KADOKAWA/a-blog CMS public serials. Catalogue order is the
// publisher's real order, not a fabricated popularity ranking. Latest is an
// explicitly labelled seven-day update feed, not a second identical catalogue.
const GENRES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("diet", "genre.diet"),
    ("otaku", "genre.otaku"),
    ("nichijou", "genre.daily"),
    ("gourmet", "genre.food"),
    ("ikikata", "genre.life"),
    ("hobby_practical", "genre.hobby"),
    ("trip", "genre.travel"),
    ("shinjin_award", "genre.award"),
    ("animal", "genre.animal"),
    ("sns", "genre.sns"),
    ("kosodate", "genre.parenting"),
    ("cat", "genre.cat"),
    ("tatiikanai", "genre.tatiikanai"),
    ("character", "genre.character"),
    ("love_story", "genre.love"),
    ("comedy", "genre.comedy"),
];
fn safe(s: &str) -> bool {
    let s = s.to_lowercase();
    ![
        "r-18",
        "r18",
        "18禁",
        "成人向け",
        "エロ",
        "官能",
        "性的虐待",
        "風俗",
    ]
    .iter()
    .any(|x| s.contains(x))
}
fn valid(s: &str) -> Result<&str> {
    let d = s.strip_prefix('a').unwrap_or(s);
    if !d.is_empty() && d.len() < 16 && d.bytes().all(|x| x.is_ascii_digit()) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn mid(v: &Value) -> Result<&str> {
    valid(
        args_id(v, "mangaId")?
            .strip_prefix("essay:")
            .ok_or("invalid_request")?,
    )
}
fn text(n: &Node, s: &str) -> String {
    n.one(s).and_then(|x| x.text().ok()).unwrap_or_default()
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        vec![
            select(r, "genre", "filter.genre", GENRES, "")?,
            select(
                r,
                "period",
                "filter.period",
                &[("all", "period.all"), ("week", "period.week")],
                "all",
            )?,
        ],
    )
}
fn settings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"settings":[{"id":"chapterOrder_essay","kind":"select","default":"desc","name":label(r,"setting.chapter_order")?,"options":[{"value":"asc","label":label(r,"sort.asc")?},{"value":"desc","label":label(r,"sort.desc")?}]}]}),
    )
}
fn work_path(href: &str) -> Result<String> {
    let u = port_support::absolute(BASE, href)?;
    if u.host_str() != Some("www.comic-essay.com") {
        return Err("parse_error");
    }
    let s = u
        .path()
        .strip_prefix("/episode/")
        .ok_or("parse_error")?
        .trim_end_matches('/');
    Ok(valid(s)?.to_string())
}
fn civil_days(y: i64, m: i64, d: i64) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d - 1 - 719468
}
fn date_days(s: &str) -> Option<i64> {
    let token = s.split_whitespace().next()?;
    let mut parts = token.split('.');
    let y = parts.next()?.parse::<i64>().ok()?;
    let m = parts.next()?.parse::<i64>().ok()?;
    let d = parts.next()?.parse::<i64>().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(civil_days(y, m, d))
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
    let period = if search {
        v["args"]["filters"]["period"].as_str().unwrap_or("all")
    } else if v["args"]["listingId"] == "latest" {
        "week"
    } else {
        "all"
    };
    if !["all", "week"].contains(&period) {
        return Err("invalid_request");
    }
    let keyword = !q.is_empty() && genre.is_empty() && period == "all";
    let mut url = Url::parse(&format!(
        "{BASE}/comics/{}{}",
        if genre.is_empty() {
            String::new()
        } else {
            format!("{genre}/")
        },
        if p == 1 {
            String::new()
        } else {
            format!("page/{p}/")
        }
    ))
    .map_err(|_| "invalid_request")?;
    if keyword {
        url = Url::parse(&format!("{BASE}/search/")).map_err(|_| "invalid_request")?;
        if p == 1 {
            url.query_pairs_mut().append_pair("keyword", q);
        } else {
            url.path_segments_mut()
                .map_err(|_| "invalid_request")?
                .clear()
                .push("search")
                .push("keyword")
                .push(q)
                .push("page")
                .push(&p.to_string())
                .push("");
        }
    }
    let doc = html(url.as_str())?;
    let mut seen = BTreeSet::new();
    let mut xs = Vec::new();
    let now = (koma_source_sdk::runtime::unix_time_ms().map_err(|_| "internal_error")? / 1000
        + 9 * 3600)
        / 86400;
    let mut old = false;
    for n in doc.all(if keyword {
        ".search-list__item"
    } else {
        ".section-col__main .thum-list__item"
    })? {
        let Some(a) = n.one("a[href*='/episode/']") else {
            continue;
        };
        let id = work_path(&a.attr("href")?)?;
        let Some(im) = a.one("img") else {
            continue;
        };
        let title = im.attr("alt")?;
        if title.is_empty() || !safe(&title) || !seen.insert(id.clone()) {
            continue;
        }
        if !keyword && !q.is_empty() && !title.to_lowercase().contains(&q.to_lowercase()) {
            continue;
        }
        if period == "week" {
            let d = date_days(&text(&n, ".thum-list__body--head__date"));
            let age = d.map(|d| now as i64 - d);
            if age.is_none_or(|d| !(0..7).contains(&d)) {
                old = true;
                continue;
            }
        }
        let mut m = item(
            &format!("essay:{id}"),
            &title,
            &image_request(&abs(&im.attr("src")?)?)?,
        );
        m["url"] = json!(format!("{BASE}/episode/{id}/"));
        let authors = n
            .all(".search-list__author--item")?
            .into_iter()
            .map(|a| a.text())
            .collect::<Result<Vec<_>>>()?;
        m["authors"] = json!(authors);
        xs.push(m);
    }
    // The site's keyword feed mixes books/news/episode hits. Only series-info
    // cards are works. A genre+keyword intersection is bounded to this genre page;
    // no empty-page continuation may cause a host to drain the global catalogue.
    let next = if (keyword || q.is_empty()) && !old && doc.one(".pager-btn__item._next a").is_some()
    {
        Some(p + 1)
    } else {
        None
    };
    Ok(list_out(xs, next))
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = mid(v)?;
    let doc = html(&format!("{BASE}/episode/{id}/"))?;
    let title = text(&doc, ".episode-info__title");
    let description = text(&doc, ".episode-info__synopsis");
    if title.is_empty() {
        return Err("parse_error");
    }
    if !safe(&title) || !safe(&description) {
        return Err("permission_denied");
    }
    let im = doc.require(".detail-title-banner._episode img")?;
    let mut m = item(
        &format!("essay:{id}"),
        &title,
        &image_request(&abs(&im.attr("src")?)?)?,
    );
    m["description"] = json!(description);
    m["url"] = json!(format!("{BASE}/episode/{id}/"));
    let authors = doc
        .all(".episode-info__author--item")?
        .into_iter()
        .map(|a| a.text())
        .collect::<Result<BTreeSet<_>>>()?;
    m["authors"] = json!(authors);
    // The generic 'serial' breadcrumb does not establish whether publication has
    // finished. Status remains unknown when the publisher has no explicit flag.
    let tags = doc
        .all(".episode-info a[href*='/comics/']")?
        .into_iter()
        .map(|n| n.text())
        .collect::<Result<BTreeSet<_>>>()?;
    m["tags"] = json!(tags);
    Ok(m)
}
fn numbers(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut n = 0usize;
    let mut in_number = false;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            n = n.saturating_mul(10).saturating_add((b - b'0') as usize);
            in_number = true;
        } else if in_number {
            out.push(n);
            n = 0;
            in_number = false;
        }
    }
    if in_number {
        out.push(n);
    }
    out
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let id = mid(v)?;
    let p = pg(v)?;
    let doc = html(&format!(
        "{BASE}/episode/{id}/{}",
        if p == 1 {
            String::new()
        } else {
            format!("page/{p}/")
        }
    ))?;
    if !safe(&text(&doc, ".episode-info__title")) || !safe(&text(&doc, ".episode-info__synopsis")) {
        return Err("permission_denied");
    }
    let mut cs = Vec::new();
    let mut seen = BTreeSet::new();
    for a in doc.all(".episode-list__item--link[href]")? {
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let prefix = format!("/read/{id}/entry-");
        let n = u
            .path()
            .strip_prefix(&prefix)
            .and_then(|x| x.strip_suffix(".html"))
            .ok_or("parse_error")?;
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            return Err("parse_error");
        }
        if !seen.insert(n.to_string()) {
            continue;
        }
        cs.push(C {
            id: format!("essay-ch:{id}:{n}"),
            title: a.text()?.trim_start_matches("NEW ").to_string(),
            url: u.to_string(),
            count: None,
            order: 0,
            locked: false,
        });
    }
    let nums = numbers(&text(&doc, ".pager-btn__foot--text"));
    let total = nums.first().copied().unwrap_or(cs.len());
    let start = nums.get(1).copied().unwrap_or(1);
    for (i, c) in cs.iter_mut().enumerate() {
        c.order = total.checked_sub(start + i).ok_or("parse_error")?;
    }
    // The publisher pages newest first. Keep its forward paging contract; sorting
    // within a returned page never alters global canonical readingOrder values.
    if v["settings"]["chapterOrder_essay"].as_str() == Some("asc") {
        cs.reverse();
    }
    let next = if !cs.is_empty() && doc.one(".pager-btn__item._next a").is_some() {
        Some(p + 1)
    } else {
        None
    };
    Ok((cs, next))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?
        .strip_prefix("essay-ch:")
        .ok_or("invalid_request")?;
    let (w, c) = id.split_once(':').ok_or("invalid_request")?;
    valid(w)?;
    if c.is_empty() || !c.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_request");
    }
    let doc = html(&format!("{BASE}/read/{w}/entry-{c}.html"))?;
    let breadcrumb = doc.require(&format!("a[href$='/episode/{w}/']"))?;
    if !safe(&breadcrumb.text()?) {
        return Err("permission_denied");
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for n in doc.all(".episode-comic__image img[src]")? {
        let u = image_request(&abs(&n.attr("src")?)?)?;
        if seen.insert(u.clone()) {
            out.push(u);
        }
    }
    Ok(out)
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.host_str() != Some("www.comic-essay.com")
        || !u.path().starts_with("/archives/")
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u.to_string())
}
