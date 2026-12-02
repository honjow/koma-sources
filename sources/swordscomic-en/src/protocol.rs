const COVER_URL: &str = "https://swordscomic.com/media/cover_13o10so.png";
const ORDER_KEY: &str = "chapterOrder_swordscomic";
const NOTES_KEY: &str = "showHoverText_swordscomic";
fn sword_image(s: &str) -> Result<Url> {
    let u = Url::parse(&abs(BASE, s)?).map_err(|_| "invalid_request")?;
    if u.path().starts_with("/cdn-cgi/image/") {
        if let Some((_, tail)) = u.path().split_once("/media/") {
            return image_url(&format!("{BASE}/media/{tail}"));
        }
    };
    image_url(u.as_str())
}
fn allowed_image_host(h: &str) -> bool {
    h == "swordscomic.com"
}
fn extra_settings(r: &[u8], xs: &mut Vec<Value>) -> Result<()> {
    if Context::from_request(r).supports(b"text_page_image_v1") {
        xs.push(json!({"id":NOTES_KEY,"kind":"toggle","name":label(r,"setting.alt")?,"default":"false"}))
    };
    Ok(())
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"series","name":label(r,"listing.series")?,"supportsPaging":false,"supportsFilters":false}]}),
    )
}
fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}
fn manga() -> Value {
    let mut m = item("swords:all", "Swords Comic", COVER_URL);
    m["authors"] = json!(["Matthew Wills"]);
    m["description"] = json!(DESCRIPTION);
    m["tags"] = json!(["Fantasy", "Comedy"]);
    m["status"] = json!("ongoing");
    m["url"] = json!(format!("{BASE}/archive/pages/"));
    m
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? > 1 {
        return Ok(list_out(vec![], None));
    };
    let q = if search {
        v["args"]["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    } else {
        if v["args"]["listingId"].as_str().unwrap_or("series") != "series" {
            return Err("invalid_request");
        };
        String::new()
    };
    let m = manga();
    let hay = format!(
        "{} {} Matthew Wills",
        m["title"].as_str().unwrap_or(""),
        DESCRIPTION
    )
    .to_lowercase();
    Ok(list_out(
        if q.is_empty() || hay.contains(&q) {
            vec![m]
        } else {
            vec![]
        },
        None,
    ))
}
fn details(v: &Value) -> Result<Value> {
    if args_id(v, "mangaId")? != "swords:all" {
        return Err("invalid_request");
    };
    Ok(manga())
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    details(v)?;
    let d = document(&format!("{BASE}/archive/pages/"))?;
    let mut cs = vec![];
    let mut seen = BTreeSet::new();
    for a in d.all("a.archive-tile")? {
        let raw = a.attr("href").unwrap_or_default();
        let url = abs(BASE, &raw)?;
        let u = Url::parse(&url).map_err(|_| "parse_error")?;
        if u.host_str() != Some("swordscomic.com") {
            continue;
        };
        let Some(id) = u
            .path()
            .strip_prefix("/comic/")
            .map(|s| s.trim_matches('/'))
            .filter(|s| valid_slug(s))
        else {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        };
        let title = opt_text(&a, "strong");
        cs.push(C {
            id: format!("swords-ch:{id}"),
            title: if title.is_empty() {
                id.to_string()
            } else {
                title
            },
            url,
            order: cs.len(),
            locked: false,
        });
    }
    finish_chapters(v, cs)
}
fn reader(v: &Value, r: &[u8]) -> Result<Vec<Value>> {
    let cid = args_id(v, "chapterId")?;
    let id = cid
        .strip_prefix("swords-ch:")
        .filter(|s| valid_slug(s))
        .ok_or("invalid_request")?;
    let d = document(&format!("{BASE}/comic/{id}/"))?;
    let image = d.one("img#comic-image").ok_or("chapter_unavailable")?;
    let u = sword_image(&image.attr("src")?)?;
    let mut pages = vec![page_value(cid, 0, u.as_str())];
    // Upstream appends a TextInterceptor page for hover text. Preserve it as a
    // native text page only when the production host explicitly supports it.
    if Context::from_request(r).supports(b"text_page_image_v1")
        && v["settings"][NOTES_KEY].as_bool() == Some(true)
    {
        if let Some(text) = image.attr("title").ok().filter(|s| !s.trim().is_empty()) {
            pages.push(json!({"id":format!("{cid}:hover"),"index":1,"image":{"kind":"text","text":{"template":"webtoon-author-notes","heading":label(r,"chapter.alt")?,"paragraphs":[text]}}}))
        }
    }
    Ok(pages)
}
