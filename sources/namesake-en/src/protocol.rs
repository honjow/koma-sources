fn allowed_image_host(h: &str) -> bool {
    h == "www.namesakecomic.com"
}
struct Page {
    slug: String,
    title: String,
    order: usize,
}
fn page_slug(s: &str) -> Result<&str> {
    if valid_slug(s) && !s.contains("..") {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn archive() -> Result<(Value, Vec<Page>)> {
    let d = document(&format!("{BASE}/comic/archive"))?;
    let mut pages = vec![];
    let mut seen = BTreeSet::new();
    // The actual reader menu is authoritative. Storyline cover intervals overlap
    // and interleave bonus pages, so do not guess chapter ranges from those covers.
    for n in d.all("select[name='comic'] option[value]")? {
        let Ok(raw) = n.attr("value") else { continue };
        let Some(s) = raw.strip_prefix("comic/").filter(|s| page_slug(s).is_ok()) else {
            continue;
        };
        if !seen.insert(s.to_string()) {
            continue;
        }
        pages.push(Page {
            slug: s.into(),
            title: n.text().unwrap_or_else(|_| s.into()),
            order: pages.len(),
        });
    }
    if pages.is_empty() {
        return Err("parse_error");
    }
    let thumb = d
        .all(".cc-storyline-contain")?
        .into_iter()
        .find_map(|n| {
            if opt_text(&n, ".cc-storyline-header") != "Prologue" {
                return None;
            }
            n.one("img")
                .and_then(|n| n.attr("src").ok())
                .and_then(|s| abs(BASE, &s).ok())
        })
        .unwrap_or_default();
    let mut m = item("namesake:main", "Namesake", &thumb);
    m["url"] = json!(format!("{BASE}/comic/the-journey-begins"));
    m["description"] = json!(DESCRIPTION);
    m["authors"] = json!(["Isabelle Melançon", "Megan Lavey-Heaton"]);
    m["tags"] = json!(["Fantasy", "Fairy tales", "Adventure"]);
    m["status"] = json!("ongoing");
    Ok((m, pages))
}
fn main_id(v: &Value) -> Result<()> {
    if args_id(v, "mangaId")? == "namesake:main" {
        Ok(())
    } else {
        Err("invalid_request")
    }
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}),
    )
}
fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"useSearchForFilters":false,"filters":[]}))
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if !search && v["args"]["listingId"].as_str().unwrap_or("catalog") != "catalog" {
        return Err("invalid_request");
    }
    if pg(v)? != 1 {
        return Ok(list_out(vec![], None));
    }
    let (m, pages) = archive()?;
    let q = if search {
        v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    } else {
        String::new()
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }
    let matches = q.is_empty()
        || format!("{} {} {}", m["title"], m["description"], m["authors"])
            .to_lowercase()
            .contains(&q)
        || pages.iter().any(|p| p.title.to_lowercase().contains(&q));
    Ok(list_out(if matches { vec![m] } else { vec![] }, None))
}
fn details(v: &Value) -> Result<Value> {
    main_id(v)?;
    archive().map(|x| x.0)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    main_id(v)?;
    let (_, pages) = archive()?;
    let cs = pages
        .into_iter()
        .map(|p| C {
            id: format!("namesake-page:{}", p.slug),
            title: p.title,
            url: format!("{BASE}/comic/{}", p.slug),
            order: p.order,
            locked: false,
        })
        .collect();
    let (cs, _) = finish_chapters(v, cs)?;
    let p = pg(v)?;
    let total = cs.len();
    let start = (p - 1).checked_mul(200).ok_or("invalid_request")?;
    let rows = cs.into_iter().skip(start).take(200).collect::<Vec<_>>();
    let next = if !rows.is_empty() && start + rows.len() < total {
        Some(p + 1)
    } else {
        None
    };
    Ok((rows, next))
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let slug = page_slug(
        args_id(v, "chapterId")?
            .strip_prefix("namesake-page:")
            .ok_or("invalid_request")?,
    )?;
    // One selected page HTML only. Never crawl the preceding 2,000+ pages.
    let u = format!("{BASE}/comic/{slug}");
    let d = document(&u)?;
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all("#cc-comicbody img[src], img#cc-comic")? {
        let Some(url) = n
            .attr("src")
            .ok()
            .and_then(|s| abs(&u, &s).ok())
            .filter(|s| {
                image_url(s).map_or(false, |u| {
                    u.path().starts_with("/comics/") && !u.path().ends_with(".avif")
                })
            })
        else {
            continue;
        };
        if seen.insert(url.clone()) {
            out.push(page_value(args_id(v, "chapterId")?, out.len(), &url))
        }
    }
    Ok(out)
}
fn image_request(v: &Value) -> Result<Value> {
    let u = image_url(args_id(v, "url")?)?;
    if u.fragment().is_some()
        || !["/comics/", "/comicsthumbs/"]
            .iter()
            .any(|p| u.path().starts_with(p))
        || !matches!(
            u.path().rsplit('.').next(),
            Some("png" | "jpg" | "jpeg" | "webp" | "gif")
        )
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
