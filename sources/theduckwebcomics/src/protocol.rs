fn slug(raw: &str) -> Result<String> {
    let u = port_support::absolute(BASE, raw)?;
    if u.scheme() != "https"
        || u.host_str() != Some("www.theduckwebcomics.com")
        || u.query().is_some()
    {
        return Err("invalid_request");
    }
    let id = u.path().trim_matches('/');
    if id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
    {
        return Err("invalid_request");
    }
    Ok(id.into())
}
fn nonadult(s: &str) -> bool {
    let s = s.to_lowercase();
    !["nsfw", "hentai", "pornographic", "erotica", "adult only"]
        .iter()
        .any(|x| s.contains(x))
}
fn search_url(q: &str, page: usize, filters: Option<&Value>, today: bool) -> Result<String> {
    let mut u = Url::parse(&format!("{BASE}/search/")).map_err(|_| "internal_error")?;
    u.query_pairs_mut()
        .append_pair("page", &page.to_string())
        .append_pair("rating", "E")
        .append_pair("search", q);
    if today {
        u.query_pairs_mut().append_pair("last_update", "today");
    }
    if let Some(a) = filters {
        for (id, options) in [
            ("type", &[("", ""), ("0", ""), ("1", "")][..]),
            ("tone", &[("", ""), ("0", ""), ("1", ""), ("3", "")][..]),
            (
                "genre",
                &[
                    ("", ""),
                    ("0", ""),
                    ("1", ""),
                    ("2", ""),
                    ("4", ""),
                    ("5", ""),
                    ("6", ""),
                    ("8", ""),
                    ("9", ""),
                    ("12", ""),
                    ("13", ""),
                    ("14", ""),
                    ("15", ""),
                    ("16", ""),
                    ("17", ""),
                    ("18", ""),
                    ("19", ""),
                ][..],
            ),
            (
                "style",
                &[
                    ("", ""),
                    ("0", ""),
                    ("1", ""),
                    ("2", ""),
                    ("3", ""),
                    ("4", ""),
                    ("5", ""),
                    ("6", ""),
                    ("7", ""),
                    ("8", ""),
                ][..],
            ),
            (
                "last_update",
                &[("", ""), ("today", ""), ("week", ""), ("month", "")][..],
            ),
        ] {
            let value = port_support::filter(a, id, options)?;
            if !value.is_empty() {
                u.query_pairs_mut().append_pair(id, value);
            }
        }
    }
    Ok(u.into())
}
fn parse_list(d: &Node) -> Result<Vec<Value>> {
    let mut xs = Vec::new();
    for c in d.all(".breadcrumb ~ div[style]")? {
        let rating = c.require(".size10")?.text()?;
        if !rating.trim().starts_with("Everyone,") || !nonadult(&c.text()?) {
            continue;
        }
        let a = c.require(".size24")?;
        let id = slug(&a.attr("href")?)?;
        let mut x = item(&id, &a.text()?, &abs(&c.require("img")?.attr("src")?)?);
        x["url"] = json!(format!("{BASE}/{id}/"));
        x["authors"] = json!([c.require(".size18")?.text()?]);
        x["description"] = json!(c.require(".comicdescparagraphs")?.text()?);
        // The public search only supplies an audience label, not a reliable
        // completed/ongoing flag. Keep unknown rather than inventing a status.
        x["tags"] = json!(["Everyone", "Original webcomic"]);
        xs.push(x);
    }
    Ok(xs)
}
fn book(id: &str) -> Result<Value> {
    slug(&format!("/{id}/"))?;
    let d = html(&search_url(&id.replace('_', " "), 1, None, false)?)?;
    parse_list(&d)?
        .into_iter()
        .find(|x| x["id"].as_str() == Some(id))
        .ok_or("not_found")
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let n = pg(v)?;
    let a = &v["args"];
    let q = if search {
        a["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let today = !search && a["listingId"].as_str() == Some("latest");
    let d = html(&search_url(q, n, search.then_some(a), today)?)?;
    Ok(list_out(
        parse_list(&d)?,
        d.one("a.next").is_some().then_some(n + 1),
    ))
}
fn filters(r: &[u8]) -> Result<Value> {
    search_filters(
        r,
        alloc::vec![
            select(
                r,
                "type",
                "filter.type",
                &[
                    ("", "filter.any"),
                    ("0", "filter.strip"),
                    ("1", "filter.story")
                ],
                ""
            )?,
            select(
                r,
                "tone",
                "filter.tone",
                &[
                    ("", "filter.any"),
                    ("0", "filter.comedy"),
                    ("1", "filter.drama"),
                    ("3", "filter.other")
                ],
                ""
            )?,
            select(
                r,
                "genre",
                "filter.genre",
                &[
                    ("", "filter.any"),
                    ("0", "filter.fantasy"),
                    ("1", "filter.parody"),
                    ("2", "filter.life"),
                    ("4", "filter.scifi"),
                    ("5", "filter.horror"),
                    ("6", "filter.abstract"),
                    ("8", "filter.adventure"),
                    ("9", "filter.noir"),
                    ("12", "filter.political"),
                    ("13", "filter.spiritual"),
                    ("14", "filter.romance"),
                    ("15", "filter.superhero"),
                    ("16", "filter.western"),
                    ("17", "filter.mystery"),
                    ("18", "filter.war"),
                    ("19", "filter.tribute")
                ],
                ""
            )?,
            select(
                r,
                "style",
                "filter.style",
                &[
                    ("", "filter.any"),
                    ("0", "filter.cartoon"),
                    ("1", "filter.american"),
                    ("2", "filter.manga"),
                    ("3", "filter.realism"),
                    ("4", "filter.sprite"),
                    ("5", "filter.sketch"),
                    ("6", "filter.experimental"),
                    ("7", "filter.photographic"),
                    ("8", "filter.stick")
                ],
                ""
            )?,
            select(
                r,
                "last_update",
                "filter.update",
                &[
                    ("", "filter.any"),
                    ("today", "filter.today"),
                    ("week", "filter.week"),
                    ("month", "filter.month")
                ],
                ""
            )?,
        ],
    )
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    book(args_id(v, "mangaId")?)
}
struct PageEntry {
    id: String,
    title: String,
}
fn groups(d: &Node) -> Result<Vec<Vec<PageEntry>>> {
    let mut groups: Vec<Vec<PageEntry>> = Vec::new();
    let options = d.all("#page_dropdown > option")?;
    for o in options.into_iter().rev() {
        let t = o.text()?;
        let id = o.attr("value")?;
        if id.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
            return Err("parse_error");
        }
        if !t.trim().starts_with('-') || groups.is_empty() {
            groups.push(Vec::new());
        }
        let group = groups.last_mut().ok_or("parse_error")?;
        group.push(PageEntry {
            id,
            title: t.trim().trim_start_matches('-').trim().to_string(),
        });
    }
    // Match upstream: pages in the newest still-growing chapter remain separate
    // chapter entries, so a new page can be detected as a new update.
    if let Some(last) = groups.pop() {
        groups.extend(last.into_iter().map(|p| alloc::vec![p]));
    }
    Ok(groups)
}
fn work_page(mid: &str, page: Option<&str>) -> Result<Node> {
    book(mid)?;
    if let Some(p) = page {
        p.parse::<u64>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("invalid_request")?;
    }
    let path = page
        .map(|p| format!("{mid}/{p}/"))
        .unwrap_or_else(|| format!("{mid}/"));
    let d = html(&format!("{BASE}/{path}"))?;
    if d.one(".yellow-box > .paranomargin").is_some() {
        return Err("chapter_locked");
    }
    Ok(d)
}
fn chapter_parts<'a>(mid: &str, cid: &'a str) -> Result<&'a str> {
    let (owner, pid) = cid.split_once('/').ok_or("invalid_request")?;
    if owner != mid || pid.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
        return Err("invalid_request");
    }
    Ok(pid)
}
fn chapters(v: &Value, _r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = args_id(v, "mangaId")?;
    let d = work_page(mid, None)?;
    let gs = groups(&d)?;
    let mut out = Vec::new();
    for (i, g) in gs.into_iter().enumerate().rev() {
        let first = g.first().ok_or("parse_error")?;
        out.push(C {
            id: format!("{mid}/{}", first.id),
            title: first.title.clone(),
            url: format!("{BASE}/{mid}/{}/", first.id),
            count: Some(g.len()),
            order: i,
        });
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let mid = args_id(v, "mangaId")?;
    let pid = chapter_parts(mid, args_id(v, "chapterId")?)?;
    let d = work_page(mid, Some(pid))?;
    let gs = groups(&d)?;
    let g = gs
        .into_iter()
        .find(|g| g.first().is_some_and(|p| p.id == pid));
    // No individual page-image resolutions here, including the first page.
    // A complete table of stable reader locators is returned immediately.
    let ids = g
        .map(|g| g.into_iter().map(|p| p.id).collect::<Vec<_>>())
        .unwrap_or_else(|| alloc::vec![pid.to_string()]);
    Ok(ids
        .into_iter()
        .map(|p| format!("{BASE}/{mid}/{p}/"))
        .collect())
}
fn image_request(raw: &str) -> Result<String> {
    let u = Url::parse(raw).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.host_str() != Some("www.theduckwebcomics.com")
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || u.query().is_some()
    {
        return Err("invalid_request");
    }
    if u.path().starts_with("/media/") {
        if ![".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|s| u.path().to_lowercase().ends_with(s))
        {
            return Err("invalid_request");
        }
        return Ok(u.into());
    }
    let path = u.path().trim_matches('/');
    let (mid, pid) = path.split_once('/').ok_or("invalid_request")?;
    let d = work_page(mid, Some(pid))?;
    let image = abs(&d.require(".page-image")?.attr("src")?)?;
    let parsed = Url::parse(&image).map_err(|_| "parse_error")?;
    if parsed.path().starts_with("/media/") {
        image_request(&image)
    } else {
        Err("parse_error")
    }
}
