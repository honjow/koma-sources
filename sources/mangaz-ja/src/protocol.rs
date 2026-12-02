use base64::{engine::general_purpose::STANDARD, Engine};

const LISTINGS: &[&str] = &[
    "mens-popular",
    "mens-new",
    "womens-popular",
    "womens-new",
    "ranking",
];
const SITE: &[&str] = &["www.mangaz.com"];
const READER: &str = "https://vw.mangaz.com";
const CDN: &[&str] = &["mangaz-books.j-comi.jp", "books.j-comi.jp"];
const PROVIDER_PAGE_SIZE: usize = 50;
const MAX_READER_CHECKS: usize = 10;

fn viewer_url(book: u64) -> String {
    format!("{READER}/virgo/view/{book}")
}

fn viewer(book: u64, series: u64) -> Result<Value> {
    let body = get(&viewer_url(book), false)?;
    // The original #doc can exceed the host HTML text buffer. Read its text
    // directly from the complete HTML response, then parse the official payload.
    let encoded = body
        .split_once("id=\"doc\"")
        .and_then(|(_, tail)| tail.split_once('>'))
        .and_then(|(_, tail)| tail.split_once('<'))
        .map(|(data, _)| data.trim())
        .filter(|data| !data.is_empty() && data.len() <= 1_500_000)
        .ok_or("permission_denied")?;
    let binary = STANDARD.decode(encoded).map_err(|_| "parse_error")?;
    let data: Value = serde_json::from_slice(&binary).map_err(|_| "parse_error")?;
    let b = &data["Book"];
    // List cards and the free-read button do not establish rating, licence,
    // and complete anonymous access. Require the same viewer evidence at
    // admission and on every direct route before publishing any reading data.
    // Book.reading can be 0 on titles the official detail marks 無料で読む.
    if b["baid"].as_u64() != Some(book)
        || b["series_id"].as_u64() != Some(series)
        || b["status"] != "open"
        || b["publication"] != "official"
        || b["site_target"].as_u64() != Some(0)
        || b["r18"].as_u64() != Some(0)
        || b["is_paid"].as_u64() != Some(0)
        || b["premium"].as_u64() != Some(0)
        || !matches!(b["category"].as_str(), Some("mens" | "womens"))
        || !matches!(b.get("trial_pages"), Some(Value::Null))
            && b["trial_pages"].as_u64() != Some(0)
        || data["User"]["login"].as_bool() != Some(false)
        || data["User"]["trial"].as_bool() != Some(false)
        || data["Location"]["host"] != BASE
    {
        return Err("permission_denied");
    }
    let count = data["Orders"]
        .as_array()
        .map(Vec::len)
        .ok_or("parse_error")?;
    // The site can include an extra cover alongside its nominal page count.
    // image_count measures the anonymous image set that the reader can open.
    if b["image_count"].as_u64() != Some(count as u64)
        || !b["pages"]
            .as_u64()
            .is_some_and(|n| n > 0 && n <= count as u64)
    {
        return Err("chapter_unavailable");
    }
    Ok(data)
}

fn accessible<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(
            "permission_denied"
            | "not_found"
            | "forbidden"
            | "auth_required"
            | "chapter_unavailable",
        ) => Ok(None),
        Err(code) => Err(code),
    }
}

fn book_path(u: &Url) -> Result<u64> {
    number(
        u.path()
            .strip_prefix("/book/detail/")
            .ok_or("invalid_request")?,
    )
}

fn work_id(id: &str) -> Result<u64> {
    number(id.strip_prefix("mz:").ok_or("invalid_request")?)
}

fn cover_url(raw: &str) -> Result<Url> {
    let url = https(raw, CDN)?;
    let Some((dir, name)) = url.path().rsplit_once('/') else {
        return Err("invalid_request");
    };
    if !dir.starts_with("/Books/")
        || url.query().is_some()
        || url.fragment().is_some()
        || !["cover", "thumb"].iter().any(|p| name.starts_with(p))
        || ![".webp", ".jpg", ".jpeg", ".png"]
            .iter()
            .any(|s| name.ends_with(s))
    {
        return Err("invalid_request");
    }
    number(dir.rsplit('/').next().ok_or("invalid_request")?)?;
    Ok(url)
}

fn work_card(series: u64, book: &Value) -> Result<Value> {
    let title = book["title"].as_str().ok_or("parse_error")?;
    let cover = book["thumb240"].as_str().and_then(|s| cover_url(s).ok());
    let mut entry = card(
        &format!("mz:{series}"),
        title,
        cover.as_ref().map(Url::as_str),
    );
    entry["links"] = json!([{"kind":"source","url":format!("{BASE}/series/detail/{series}")}]);
    Ok(entry)
}

fn candidate(row: &Node) -> Option<(u64, u64)> {
    if row.one(".iconConsent").is_some() {
        return None;
    }
    let link = row.one("a[href*='/series/detail/']")?.attr("href").ok()?;
    let url = https(&link, SITE).ok()?;
    let series = number(url.path().strip_prefix("/series/detail/")?).ok()?;
    let img = row
        .one("img[data-src]")
        .or_else(|| row.one("a[href*='/series/detail/'] img"))?;
    let cover = img
        .attr("data-src")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| img.attr("src").ok())?;
    let url = cover_url(&cover).ok()?;
    let book = number(url.path().rsplit_once('/')?.0.rsplit('/').next()?).ok()?;
    Some((series, book))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let cursor = cursor(v)? - 1;
    let (category, sort, ranking, q) = if search {
        let q = query(v)?;
        if q.is_empty() {
            return Ok(port_support::items(vec![], None));
        }
        ("", "popular", false, q)
    } else if arg(v, "listingId")? == "ranking" {
        ("", "popular", true, "")
    } else {
        match arg(v, "listingId")? {
            "mens-popular" => ("mens", "popular", false, ""),
            "mens-new" => ("mens", "new", false, ""),
            "womens-popular" => ("womens", "popular", false, ""),
            "womens-new" => ("womens", "new", false, ""),
            _ => return Err("invalid_request"),
        }
    };
    let provider_page = cursor / PROVIDER_PAGE_SIZE + 1;
    let first_search = search && provider_page == 1;
    let mut url = https(
        match (ranking, first_search) {
            (true, _) => "/ranking/views/",
            (_, true) => "/title/index",
            _ => "/title/addpage_renewal",
        },
        SITE,
    )?;
    if first_search {
        url.query_pairs_mut().append_pair("query", q);
    } else if !ranking {
        let publication = if search { "" } else { "official" };
        url.query_pairs_mut().extend_pairs([
            ("type", publication),
            ("category", category),
            ("sort", sort),
            ("query", q),
            ("page", &provider_page.to_string()),
        ]);
    }
    let doc = Node::parse(&get(url.as_str(), !ranking && !first_search)?)?;
    let rows = doc.all(if ranking {
        ".rankingListThum > li"
    } else if first_search {
        "section.gridContents:not(.lineTop) > ul.thumList > li"
    } else {
        "body > li"
    })?;
    let offset = if ranking {
        cursor
    } else {
        cursor % PROVIDER_PAGE_SIZE
    };
    let mut checked = 0;
    let mut end = offset;
    let mut seen: BTreeSet<_> = rows
        .iter()
        .take(offset)
        .filter_map(candidate)
        .map(|(series, _)| series)
        .collect();
    let mut items = vec![];
    for row in rows.iter().skip(offset) {
        end += 1;
        let Some((series, book)) = candidate(row) else {
            continue;
        };
        if !seen.insert(series) {
            continue;
        }
        checked += 1;
        if let Some(data) = accessible(viewer(book, series))? {
            let b = &data["Book"];
            if category.is_empty() || b["category"] == category {
                items.push(work_card(series, b)?);
            }
        }
        // Bound anonymous reader checks per operation, while advancing the raw
        // cursor even when the unavailable entries were removed.
        if checked == MAX_READER_CHECKS {
            break;
        }
    }
    let next = if end < rows.len() {
        Some(cursor + end - offset + 1)
    } else if !ranking && rows.len() == PROVIDER_PAGE_SIZE {
        Some(provider_page * PROVIDER_PAGE_SIZE + 1)
    } else {
        None
    };
    Ok(port_support::items(items, next))
}

fn series_books(series: u64) -> Result<Vec<u64>> {
    let doc = Node::parse(&get(&format!("{BASE}/series/detail/{series}"), false)?)?;
    let volumes = doc.all(".itemList li.series_sort")?;
    let mut books = vec![];
    let mut seen = BTreeSet::new();
    if volumes.is_empty() {
        let button = doc
            .one(".bookread .open-viewer[data-id]")
            .ok_or("permission_denied")?;
        books.push(number(&button.attr("data-id")?)?);
    } else {
        // The site emits latest volume first. Preserve its inverse rather
        // than deriving reading positions from the display names.
        for row in volumes.into_iter().rev() {
            let link = row.require("a[href*='/book/detail/']")?.attr("href")?;
            let book = book_path(&https(&link, SITE)?)?;
            if seen.insert(book) {
                books.push(book);
            }
        }
    }
    Ok(books)
}

fn details(v: &Value) -> Result<Value> {
    let series = work_id(arg(v, "mangaId")?)?;
    for book in series_books(series)? {
        let Some(data) = accessible(viewer(book, series))? else {
            continue;
        };
        let mut card = work_card(series, &data["Book"])?;
        card["description"] = data["Book"]["description"].clone();
        if let Some(authors) = data["Authors"].as_object() {
            card["authors"] = json!(authors
                .values()
                .filter_map(|v| v["name"].as_str())
                .collect::<Vec<_>>());
        }
        return Ok(card);
    }
    Err("permission_denied")
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let series = work_id(id)?;
    let mut episodes = vec![];
    for book in series_books(series)? {
        let Some(data) = accessible(viewer(book, series))? else {
            continue;
        };
        let b = &data["Book"];
        episodes.push(Episode {
            id: format!("mz-ch:{series}:{book}"),
            title: b["title"].as_str().ok_or("parse_error")?.to_string(),
            url: viewer_url(book),
            number: b["volume"].as_str().and_then(|s| s.parse().ok()),
            pages: b["pages"].as_u64().and_then(|n| usize::try_from(n).ok()),
            published: None,
        });
    }
    if episodes.is_empty() {
        return Err("permission_denied");
    }
    Ok(episodes)
}

fn episode_key(id: &str) -> Result<(u64, u64)> {
    let (series, book) = id
        .strip_prefix("mz-ch:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    Ok((number(series)?, number(book)?))
}

fn pages(v: &Value) -> Result<Value> {
    let id = arg(v, "chapterId")?;
    let (series, book) = episode_key(id)?;
    let data = viewer(book, series)?;
    let table = data["Orders"].as_array().ok_or("parse_error")?;
    let mut order: Vec<_> = table
        .iter()
        .map(|p| Ok((p["no"].as_u64().ok_or("parse_error")?, p)))
        .collect::<Result<_>>()?;
    order.sort_unstable_by_key(|(n, _)| *n);
    let mut pages = vec![];
    for (index, (n, page)) in order.into_iter().enumerate() {
        if n != index as u64 {
            return Err("parse_error");
        }
        let url = scrambled_url(&data["Location"], page, book)?;
        pages.push(json!({"id":format!("{id}:{n}"),"index":index,
            "image":{"kind":"url","url":url.as_str()}}));
    }
    Ok(json!({"chapterId":id,"pages":pages}))
}

fn scrambled_url(location: &Value, order: &Value, book: u64) -> Result<Url> {
    let base = https(location["base"].as_str().ok_or("parse_error")?, CDN)?;
    let dirname = slug(location["scramble_dir"].as_str().ok_or("parse_error")?)?;
    let file = order["name"].as_str().ok_or("parse_error")?;
    let root = format!("/Books/{}/{book}/", book / 1000);
    if base.path() != root
        || base.query().is_some()
        || base.fragment().is_some()
        || !file.strip_suffix(".jpg").is_some_and(|s| slug(s).is_ok())
    {
        return Err("parse_error");
    }
    base.join(&format!("{dirname}/{file}"))
        .map_err(|_| "parse_error")
}

fn resolve(v: &Value, r: &[u8]) -> Result<Value> {
    let id = arg(v, "pageId")?;
    let raw = arg(v, "url")?;
    if work_id(id).is_ok() {
        return Ok(json!({"url":cover_url(raw)?.as_str(),"headers":image_headers()}));
    }
    let (episode, no) = id.rsplit_once(':').ok_or("invalid_request")?;
    let (series, book) = episode_key(episode)?;
    let n = no
        .parse::<u64>()
        .ok()
        .filter(|n| n.to_string() == no)
        .ok_or("invalid_request")?;
    if !source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
        return Err("host_feature_required");
    }
    let doc = viewer(book, series)?;
    let order = doc["Orders"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .find(|page| page["no"].as_u64() == Some(n))
        .ok_or("not_found")?;
    let url = scrambled_url(&doc["Location"], order, book)?;
    if url.as_str() != raw {
        return Err("invalid_request");
    }
    let pixels = serde_json::to_string(&order["scramble"]).map_err(|_| "parse_error")?;
    if !order["scramble"].is_object() || pixels.len() > 64 * 1024 {
        return Err("parse_error");
    }
    Ok(
        json!({"url":url.as_str(), "headers":{"Referer":format!("{READER}/"),
        "User-Agent":port_support::MOBILE_IMAGE_AGENT},
        "requiredImageDecode":{"kind":"wasm_image_v1","pixels":pixels}}),
    )
}
