const HOST: &str = "www.sleeplessdomain.com";
const ARCHIVE: &str = "https://www.sleeplessdomain.com/comic/archive";
const WORK: &str = "sd:main";
const COVER: &str = "https://www.sleeplessdomain.com/comicsthumbs/1438655415-chaptercover.png";
const AUTHORS: &[&str] = &["Mary Cagle", "Oskar Vega (chapters 1–2)"];
const TAGS: &[&str] = &["Magical girls", "Fantasy", "Mystery"];
const READER_IMAGE: &str = "img#cc-comic[src]";
const IMAGE_PREFIXES: &[&str] = &["/comics/", "/comicsthumbs/"];
fn story_slug(s: &str) -> bool {
    valid_slug(s) && (s.starts_with("chapter-") || s.starts_with("interstitial"))
}
fn is_reader(url: &Url) -> bool {
    url.query().is_none() && url.path().strip_prefix("/comic/").is_some_and(story_slug)
}
struct Arc {
    title: String,
    slugs: Vec<String>,
}
fn arc_title(label: &str) -> Option<String> {
    let (_, title) = label.split_once(" - ")?;
    let title = title.trim();
    let full = title.to_ascii_lowercase();
    if let Some(rest) = full.strip_prefix("chapter ") {
        let n = rest.split_whitespace().next()?;
        if n == "???" || n.bytes().all(|b| b.is_ascii_digit()) {
            return Some(format!("Chapter {n}"));
        }
    }
    if full.starts_with("interstitial") {
        let name = title.split(" (").next().unwrap_or(title);
        return Some(name.to_string());
    }
    None
}
fn arcs() -> Result<Vec<Arc>> {
    let doc = document(ARCHIVE)?;
    let mut groups: Vec<Arc> = vec![];
    let mut seen = BTreeSet::new();
    for node in doc.all("select[name=comic] option[value^='comic/']")? {
        let value = node.attr("value")?;
        let Some(slug) = value.strip_prefix("comic/").filter(|p| story_slug(p)) else {
            continue;
        };
        let Some(title) = arc_title(&node.text()?) else {
            continue;
        };
        if !seen.insert(slug.to_string()) {
            continue;
        }
        if let Some(last) = groups.last_mut().filter(|last| last.title == title) {
            last.slugs.push(slug.to_string());
        } else {
            groups.push(Arc {
                title,
                slugs: vec![slug.to_string()],
            });
        }
    }
    if groups.is_empty() {
        return Err("parse_error");
    }
    Ok(groups)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    if args_id(v, "mangaId")? != WORK {
        return Err("invalid_request");
    }
    let rows = arcs()?
        .into_iter()
        .enumerate()
        .map(|(order, arc)| {
            let key = &arc.slugs[0];
            C {
                id: format!("sd-ch:{key}"),
                title: arc.title,
                url: format!("{BASE}/comic/{key}"),
                order,
                locked: false,
            }
        })
        .collect();
    chapter_rows(v, rows)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let key = chapter
        .strip_prefix("sd-ch:")
        .filter(|s| story_slug(s))
        .ok_or("invalid_request")?;
    let arc = arcs()?
        .into_iter()
        .find(|a| a.slugs.first().is_some_and(|s| s == key))
        .ok_or("not_found")?;
    Ok(arc
        .slugs
        .into_iter()
        .enumerate()
        .map(|(i, slug)| page_value(chapter, i, &format!("{BASE}/comic/{slug}#koma-page")))
        .collect())
}
fn allowed_image_host(host: &str) -> bool {
    host == HOST
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":false,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut result = json!({"filters":[{"id":"status","type":"select","scope":"search",
        "name":label(r,"filter.status")?,"default":"",
        "options":[{"value":"","label":label(r,"filter.all")?},
            {"value":"ongoing","label":label(r,"status.ongoing")?},
            {"value":"completed","label":label(r,"status.completed")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        result["useSearchForFilters"] = json!(true);
    }
    Ok(result)
}
fn work() -> Value {
    let mut row = item(WORK, NAME, COVER);
    row["authors"] = json!(AUTHORS);
    row["description"] = json!(DESCRIPTION);
    row["status"] = json!("ongoing");
    row["tags"] = json!(TAGS);
    row["url"] = json!(ARCHIVE);
    row
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let (query, status) = if search {
        (
            v["args"]["query"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_lowercase(),
            v["args"]["filters"]["status"].as_str().unwrap_or(""),
        )
    } else {
        ("".into(), "")
    };
    if query.len() > 256 || !["", "ongoing", "completed"].contains(&status) {
        return Err("invalid_request");
    }
    let matches = pg(v)? == 1
        && status != "completed"
        && (query.is_empty()
            || NAME.to_lowercase().contains(&query)
            || DESCRIPTION.to_lowercase().contains(&query));
    Ok(list_out(if matches { vec![work()] } else { vec![] }, None))
}
fn details(v: &Value) -> Result<Value> {
    if args_id(v, "mangaId")? != WORK {
        return Err("invalid_request");
    }
    Ok(work())
}
fn chapter_rows(v: &Value, mut rows: Vec<C>) -> Result<(Vec<C>, Option<usize>)> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    let page = pg(v)?;
    let start = (page - 1) * 100;
    let next = (start + 100 < rows.len()).then_some(page + 1);
    Ok((rows.into_iter().skip(start).take(100).collect(), next))
}
fn direct_image(url: &Url) -> bool {
    url.fragment().is_none()
        && IMAGE_PREFIXES.iter().any(|p| url.path().starts_with(p))
        && matches!(
            url.path().rsplit('.').next(),
            Some("png" | "jpg" | "jpeg" | "webp" | "gif")
        )
}
fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page") && is_reader(&url) {
        url.set_fragment(None);
        let doc = document(url.as_str())?;
        let src = doc.require(READER_IMAGE)?.attr("src")?;
        url = image_url(port_support::absolute(BASE, &src)?.as_str())?;
    }
    if !direct_image(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
