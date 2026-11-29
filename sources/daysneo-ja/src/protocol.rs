fn safe(s: &str) -> bool {
    let s = s.to_lowercase();
    !["18禁", "r-18", "r18", "成人向け", "エロ", "官能", "nsfw"]
        .iter()
        .any(|w| s.contains(w))
}
fn valid(s: &str) -> Result<&str> {
    if s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
const GENRES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("1", "genre.fantasy"),
    ("2", "genre.romance"),
    ("3", "genre.action"),
    ("4", "genre.sports"),
    ("5", "genre.delinquent"),
    ("6", "genre.horror"),
    ("7", "genre.mystery"),
    ("8", "genre.history"),
    ("9", "genre.scifi"),
    ("10", "genre.comedy"),
    ("11", "genre.essay"),
    ("12", "genre.nonfiction"),
    ("13", "genre.work"),
    ("14", "genre.bl"),
    ("16", "genre.yuri"),
    ("17", "genre.daily"),
    ("19", "genre.other"),
];
const RANKS: &[(&str, &str)] = &[
    ("all", "rank.all"),
    ("yearly", "rank.year"),
    ("monthly", "rank.month"),
    ("weekly", "rank.week"),
    ("new", "rank.new"),
    ("fuatured", "rank.featured"),
];
const THEMES: &[(&str, &str)] = &[
    ("46", "theme.hike"),
    ("1", "theme.seinen"),
    ("2", "theme.josei"),
    ("13", "theme.shonen"),
    ("15", "theme.shojo"),
    ("3", "theme.beginner"),
    ("4", "theme.debut"),
    ("5", "theme.heisei"),
    ("14", "theme.minor"),
    ("6", "theme.pro"),
    ("7", "theme.advice"),
    ("8", "theme.assistant"),
    ("9", "theme.writer"),
    ("10", "theme.artist"),
    ("12", "theme.first"),
    ("17", "genre.yuri"),
    ("18", "genre.bl"),
    ("19", "theme.vertical"),
    ("21", "theme.yonkoma"),
];
fn filters(r: &[u8]) -> Result<Value> {
    let mut fs = vec![
        select(r, "ranking", "filter.ranking", RANKS, "all")?,
        select(
            r,
            "status",
            "filter.status",
            &[
                ("", "filter.all"),
                ("0", "status.ongoing"),
                ("1", "status.completed"),
            ],
            "",
        )?,
        select(r, "genre", "filter.genre", GENRES, "")?,
    ];
    let mut t = select(r, "themes", "filter.themes", THEMES, "")?;
    t["type"] = json!("multiselect");
    t["default"] = json!([]);
    fs.push(t);
    search_filters(r, fs)
}
fn settings(_: &[u8]) -> Result<Value> {
    Ok(json!({"settings":[]}))
}
fn work_id(h: &str) -> Result<String> {
    let u = port_support::absolute(BASE, h)?;
    let p = u
        .path()
        .strip_prefix("/sp/")
        .unwrap_or(u.path().trim_start_matches('/'));
    let s = p
        .strip_prefix("works/")
        .ok_or("parse_error")?
        .split('/')
        .next()
        .ok_or("parse_error")?
        .trim_end_matches(".html");
    Ok(valid(s)?.to_string())
}
fn card(n: &Node) -> Result<Option<Value>> {
    let Some(a) = n.one("strong a[href*='/works/']") else {
        return Ok(None);
    };
    let title = a.text()?;
    if !safe(&title) {
        return Ok(None);
    };
    let id = work_id(&a.attr("href")?)?;
    let img = n.require("div.img img")?;
    let cover = image_request(&abs(&img.attr("src")?)?)?;
    let mut m = item(&id, &title, &cover);
    if let Some(a) = n.one("p.author a") {
        m["authors"] = json!([a.text()?])
    }
    if let Some(d) = n.one("dd > p.mt20") {
        m["description"] = json!(d.text()?)
    }
    m["status"] = json!(match n
        .one("p.icon:not(.ml0) span")
        .and_then(|n| n.text().ok())
        .as_deref()
    {
        Some("連載中") => "ongoing",
        Some("完結済み") => "completed",
        _ => "unknown",
    });
    Ok(Some(m))
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let f = &v["args"]["filters"];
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
    let status = if search {
        port_support::filter(&v["args"], "status", &[("", ""), ("0", ""), ("1", "")])?
    } else {
        ""
    };
    let themes = f["themes"].as_array().filter(|_| search);
    let structural_filters = !genre.is_empty() || themes.is_some_and(|a| !a.is_empty());
    let mut u;
    if q.is_empty() && genre.is_empty() && status.is_empty() && themes.is_none_or(|a| a.is_empty())
    {
        let ranking = if search {
            let s = f["ranking"].as_str().unwrap_or("all");
            if !RANKS.iter().any(|(x, _)| *x == s) {
                return Err("invalid_request");
            };
            s
        } else {
            match v["args"]["listingId"].as_str().unwrap_or("popular") {
                "popular" => "all",
                "latest" => "new",
                _ => return Err("invalid_request"),
            }
        };
        u = Url::parse(&format!("{BASE}/sp/ranking/{ranking}/")).map_err(|_| "invalid_request")?;
    } else {
        u = Url::parse(&format!("{BASE}/sp/search/")).map_err(|_| "invalid_request")?;
        // Status is available on keyword-result cards: keep free_word so this
        // stays within the small keyword feed, then filter status locally. Using
        // the global status feed here makes hosts auto-drain dozens of empty pages.
        // Genre/themes are absent from cards, so those still use the filtered
        // feed; an empty intersection below is terminal, never an empty next page.
        for (k, val) in [
            ("free_word", if structural_filters { "" } else { q }),
            ("genre_id", genre),
            (
                "status",
                if q.is_empty() || structural_filters {
                    status
                } else {
                    ""
                },
            ),
        ] {
            if !val.is_empty() {
                u.query_pairs_mut().append_pair(k, val);
            }
        }
        if let Some(a) = themes {
            if a.len() > THEMES.len() {
                return Err("invalid_request");
            };
            for t in a {
                let s = t.as_str().ok_or("invalid_request")?;
                if !THEMES.iter().any(|(x, _)| *x == s) {
                    return Err("invalid_request");
                };
                u.query_pairs_mut().append_pair("theme_id[]", s);
            }
        }
        u.query_pairs_mut().append_pair("search", "");
    }
    u.query_pairs_mut()
        .append_pair("page_num", &page.to_string());
    let doc = html(u.as_str())?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for n in doc.all("ul.tile > li")? {
        if let Some(m) = card(&n)? {
            if !q.is_empty()
                && match status {
                    "0" => m["status"] != "ongoing",
                    "1" => m["status"] != "completed",
                    _ => false,
                }
            {
                continue;
            }
            if structural_filters && !q.is_empty() {
                let haystack = format!(
                    "{} {} {}",
                    m["title"].as_str().unwrap_or(""),
                    m["description"].as_str().unwrap_or(""),
                    m["authors"]
                )
                .to_lowercase();
                if !q
                    .to_lowercase()
                    .split_whitespace()
                    .all(|word| haystack.contains(word))
                {
                    continue;
                }
            }
            if seen.insert(m["id"].as_str().unwrap_or("").to_string()) {
                items.push(m)
            }
        }
    }
    let next = if !q.is_empty() && items.is_empty() {
        None
    } else {
        doc.one("li.last a").map(|_| page + 1)
    };
    Ok(list_out(items, next))
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = valid(args_id(v, "mangaId")?)?;
    let u = format!("{BASE}/sp/works/{id}.html");
    let doc = html(&u)?;
    let n = doc.require("div.inner.top")?;
    let title = n.require("p.f150")?.text()?;
    if !safe(&title) {
        return Err("permission_denied");
    };
    let mut m = item(
        id,
        &title,
        &image_request(&abs(&n.require("div.img img")?.attr("src")?)?)?,
    );
    m["url"] = json!(format!("{BASE}/works/{id}.html"));
    m["authors"] = json!([n.require("p.author a")?.text()?]);
    let tags = n
        .all("ul.dspFbx li a span")?
        .into_iter()
        .filter_map(|n| n.text().ok())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if !safe(&tags.join(" ")) {
        return Err("permission_denied");
    };
    m["tags"] = json!(tags);
    m["description"] = json!(n
        .one("div.p10:not(#favorite) > div:not([class])")
        .and_then(|x| x.text().ok())
        .unwrap_or_default());
    Ok(m)
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let id = valid(args_id(v, "mangaId")?)?;
    let doc = html(&format!("{BASE}/sp/works/{id}.html"))?;
    let mut cs = Vec::new();
    let mut seen = BTreeSet::new();
    for a in doc.all("strong a[href*='/episode/']")? {
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let (work, ep) = u
            .path()
            .trim_start_matches("/sp/")
            .trim_start_matches('/')
            .trim_start_matches("works/")
            .split_once("/episode/")
            .ok_or("parse_error")?;
        let ep = valid(ep.trim_end_matches(".html"))?;
        if valid(work)? != id {
            return Err("parse_error");
        };
        let cid = format!("{id}/{ep}");
        if seen.insert(cid.clone()) {
            cs.push(C {
                id: cid,
                title: a.text()?,
                url: format!("{BASE}/works/{id}/episode/{ep}.html"),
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
    valid(w)?;
    valid(e)?;
    let b = http(&format!("{BASE}/sp/works/{w}/episode/{e}.html"), None)?;
    // One public document contains the complete ordered table. No per-page sweep.
    let mut images = alloc::collections::BTreeMap::new();
    for part in b.split("#page_' + ").skip(1) {
        let Some((idx, rest)) = part.split_once(").attr(\"src\", \"") else {
            continue;
        };
        let Some((u, _)) = rest.split_once('"') else {
            continue;
        };
        if let Ok(i) = idx.parse::<usize>() {
            images.insert(i, image_request(u)?);
        }
    }
    if images.is_empty() {
        let doc = Node::parse(&b)?;
        for (i, n) in doc.all("img.lazy[src*='/work/p_']")?.iter().enumerate() {
            images.insert(i, image_request(&abs(&n.attr("src")?)?)?);
        }
    }
    Ok(images.into_values().collect())
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https" || !matches!(u.host_str(), Some("img.daysneo.com")) {
        return Err("invalid_request");
    };
    Ok(u.to_string())
}
