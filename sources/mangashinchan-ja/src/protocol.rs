// First-party public HTML protocol. Purchase-only archive entries have no
// reader URL; never invent IDs or expose preview material as full free chapters.
const SERIES: &[&str] = &[
    "new-shinchan-saimaru",
    "youkaivacation-comicarise",
    "hiroshi-hirumeshi-saimaru",
    "new-shinchan",
    "new-shinchan-webtoon",
    "shinchan",
    "hiroshi-hirumeshi",
    "shinchan-movie-comicarise",
];
fn valid(s: &str) -> Result<&str> {
    if SERIES.contains(&s) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn slug(v: &Value) -> Result<&str> {
    valid(
        args_id(v, "mangaId")?
            .strip_prefix("shinchan:")
            .ok_or("invalid_request")?,
    )
}
fn txt(n: &Node, s: &str) -> String {
    n.one(s).and_then(|x| x.text().ok()).unwrap_or_default()
}
fn category(s: &str) -> &str {
    if s.contains("hiroshi") {
        "hiroshi"
    } else if s.contains("movie") || s.contains("youkai") {
        "movie"
    } else {
        "shinchan"
    }
}
fn edition(s: &str) -> &str {
    if s.ends_with("saimaru") {
        "serial"
    } else if s.contains("webtoon") {
        "vertical"
    } else {
        "daily"
    }
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        vec![
            select(
                r,
                "series",
                "filter.series",
                &[
                    ("", "filter.all"),
                    ("shinchan", "series.shinchan"),
                    ("hiroshi", "series.hiroshi"),
                    ("movie", "series.movie"),
                ],
                "",
            )?,
            select(
                r,
                "edition",
                "filter.edition",
                &[
                    ("", "filter.all"),
                    ("daily", "edition.daily"),
                    ("serial", "edition.serial"),
                    ("vertical", "edition.vertical"),
                ],
                "",
            )?,
            select(
                r,
                "sort",
                "filter.sort",
                &[
                    ("catalog", "sort.catalog"),
                    ("updated", "sort.updated"),
                    ("title", "sort.title"),
                ],
                "catalog",
            )?,
        ],
    )
}
fn settings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"settings":[{"id":"chapterOrder_shinchan","kind":"select","default":"desc","name":label(r,"setting.chapter_order")?,"options":[{"value":"asc","label":label(r,"sort.asc")?},{"value":"desc","label":label(r,"sort.desc")?}]}]}),
    )
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? != 1 {
        return Ok(list_out(vec![], None));
    }
    let doc = html(&format!("{BASE}/"))?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let q = if search {
        v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    } else {
        String::new()
    };
    let c = if search {
        port_support::filter(
            &v["args"],
            "series",
            &[("", ""), ("shinchan", ""), ("hiroshi", ""), ("movie", "")],
        )?
    } else {
        ""
    };
    let ed = if search {
        port_support::filter(
            &v["args"],
            "edition",
            &[("", ""), ("daily", ""), ("serial", ""), ("vertical", "")],
        )?
    } else {
        ""
    };
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("catalog")
    } else if v["args"]["listingId"] == "latest" {
        "updated"
    } else {
        "catalog"
    };
    if !["catalog", "updated", "title"].contains(&sort) {
        return Err("invalid_request");
    }
    for a in doc.all("a[href*='/episode/']")? {
        if a.one(".header__modal-logo img").is_none() {
            continue;
        }
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let s = u
            .path()
            .trim_start_matches('/')
            .split('/')
            .next()
            .ok_or("parse_error")?;
        valid(s)?;
        if !seen.insert(s.to_string()) {
            continue;
        }
        let im = a.require(".header__modal-logo img")?;
        let t = im.attr("alt")?;
        if (!q.is_empty() && !t.to_lowercase().contains(&q))
            || (!c.is_empty() && category(s) != c)
            || (!ed.is_empty() && edition(s) != ed)
        {
            continue;
        }
        let mut m = item(
            &format!("shinchan:{s}"),
            &t,
            &image_request(&im.attr("src")?)?,
        );
        m["url"] = json!(format!("{BASE}/{s}"));
        let date = txt(&a, ".update-date");
        let date = date.split_whitespace().next().unwrap_or("");
        let mut bits = date.split('.');
        let month = bits.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let day = bits.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        // MM.DD is the site's public update label. Calendar-independent sorting uses
        // its cyclic day-of-year distance from the supported read-only host clock.
        let unix = koma_source_sdk::runtime::unix_time_ms().map_err(|_| "internal_error")? / 1000
            + 9 * 3600;
        let today = month_day_from_days((unix / 86400) as i64);
        let key = month * 32 + day;
        let now = today.0 * 32 + today.1;
        let age = if key <= now {
            now - key
        } else {
            384 + now - key
        };
        rows.push((m, age));
    }
    if sort == "updated" {
        rows.sort_by_key(|(_, age)| *age);
    } else if sort == "title" {
        rows.sort_by(|(a, _), (b, _)| a["title"].as_str().cmp(&b["title"].as_str()));
    }
    Ok(list_out(rows.into_iter().map(|x| x.0).collect(), None))
}
fn month_day_from_days(days: i64) -> (u64, u64) {
    // Gregorian civil date from days since Unix epoch, including leap years.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (
        (mp + if mp < 10 { 3 } else { -9 }) as u64,
        (doy - (153 * mp + 2) / 5 + 1) as u64,
    )
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let s = slug(v)?;
    let doc = html(&format!("{BASE}/{s}"))?;
    let logo = doc
        .all("img[src*='/asset_data/book_imgs/']")?
        .into_iter()
        .last()
        .ok_or("parse_error")?;
    let mut m = item(
        &format!("shinchan:{s}"),
        &logo.attr("alt")?,
        &image_request(&logo.attr("src")?)?,
    );
    m["description"] = json!(txt(&doc, ".-about span"));
    let names = doc
        .all("h4 a[href*='/author/']")?
        .into_iter()
        .map(|a| a.text())
        .collect::<Result<BTreeSet<_>>>()?;
    m["authors"] = json!(names);
    m["url"] = json!(format!("{BASE}/{s}"));
    // Publishing schedule describes this web edition, not the print series' end.
    // No explicit completion flag is published, so status remains unknown.
    let tags = doc
        .all("li.row.item__list .tags a")?
        .into_iter()
        .map(|a| a.text())
        .collect::<Result<BTreeSet<_>>>()?;
    m["tags"] = json!(tags);
    Ok(m)
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let s = slug(v)?;
    let doc = html(&format!("{BASE}/{s}"))?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for n in doc.all("li.row.item__list")? {
        let Some(a) = n.one("h3 a[href*='/episode/']") else {
            continue;
        };
        if n.one("img[src*='icon_buy']").is_some() {
            continue;
        }
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let prefix = format!("/{s}/episode/");
        let ep = u.path().strip_prefix(&prefix).ok_or("parse_error")?;
        if ep.is_empty() || !ep.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("parse_error");
        }
        if !seen.insert(ep.to_string()) {
            continue;
        }
        let date = txt(&n, ".item__list-text p");
        let fields = date
            .split('.')
            .filter_map(|x| x.trim().parse::<u64>().ok())
            .collect::<Vec<_>>();
        let date_key = fields.first().copied().unwrap_or(0) * 10000
            + fields.get(1).copied().unwrap_or(0) * 100
            + fields.get(2).copied().unwrap_or(0);
        // Permanent first episodes share a republish date. Break that tie by
        // the original numeric episode prefix so 001 precedes 002 and 003.
        let number = ep
            .split('-')
            .next()
            .and_then(|x| x.parse::<u64>().ok())
            .unwrap_or(0);
        let key = (date_key, number);
        rows.push((
            key,
            C {
                id: format!("shinchan-ch:{s}/{ep}"),
                title: a.text()?,
                url: u.to_string(),
                count: None,
                order: 0,
                locked: false,
            },
        ));
    }
    rows.sort_by_key(|x| x.0);
    let mut cs = rows
        .into_iter()
        .enumerate()
        .map(|(i, (_, mut c))| {
            c.order = i;
            c
        })
        .collect::<Vec<_>>();
    if v["settings"]["chapterOrder_shinchan"].as_str() != Some("asc") {
        cs.reverse();
    }
    Ok((cs, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?
        .strip_prefix("shinchan-ch:")
        .ok_or("invalid_request")?;
    let (s, ep) = id.split_once('/').ok_or("invalid_request")?;
    valid(s)?;
    if ep.is_empty() || !ep.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("invalid_request");
    }
    // Verify the publisher still exposes this exact episode as a free reader.
    // The catalogue request is not an image-page prescan: it enforces expiry.
    let w = html(&format!("{BASE}/{s}"))?;
    let target = format!("{BASE}/{s}/episode/{ep}");
    if !w
        .all("li.row.item__list h3 a[href*='/episode/']")?
        .iter()
        .any(|a| a.attr("href").ok().as_deref() == Some(&target))
    {
        return Err("chapter_locked");
    }
    let doc = html(&target)?;
    let mut seen = BTreeSet::new();
    let mut xs = Vec::new();
    for im in doc.all("img[src*='/book_data/article_data/']")? {
        let u = image_request(&im.attr("src")?)?;
        if seen.insert(u.clone()) {
            xs.push(u);
        }
    }
    if xs.is_empty() && doc.one("#content[data-ptbinb]").is_some() {
        return legacy_pages(&doc, &target);
    }
    // additional_pages/images are promotions, not manga pages.
    Ok(xs)
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.host_str() != Some("manga-shinchan.com")
        || !(u.path().starts_with("/book_data/") || u.path().starts_with("/asset_data/book_imgs/"))
    {
        return Err("invalid_request");
    }
    Ok(u.to_string())
}
