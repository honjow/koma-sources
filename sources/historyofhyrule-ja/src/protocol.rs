const INDEX: &str = "/publications/manga_index_lang.php";
const HISTORIA: &str = "book_hyrulehistoria";
fn allowed_image_host(host: &str) -> bool {
    host == "historyofhyrule.com"
}
fn folder(id: &str) -> bool {
    id.starts_with("manga_") || id.starts_with("guide_") || id == HISTORIA
}
fn volume_url(id: &str) -> Result<String> {
    if !folder(id)
        || !id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
    {
        return Err("invalid_request");
    }
    Ok(format!("{BASE}/publications/{id}/"))
}
struct Volume {
    id: String,
    title: String,
    author: String,
    cover_url: String,
    group: &'static str,
}
fn catalogue() -> Result<Vec<Volume>> {
    let body = http(&format!("{BASE}{INDEX}"))?;
    let (_, section) = body.split_once("name=\"japanese\"").ok_or("parse_error")?;
    let (section, _) = section
        .split_once("name=\"translated\"")
        .ok_or("parse_error")?;
    let doc = Node::parse(section)?;
    let mut volumes = vec![];
    for card in doc.all("div#cardbg")? {
        // Some title/thumbnail links lead to English. Follow the flag's parent instead.
        let mut path = None;
        for link in card.all("div#card a[href]")? {
            if link.one("img[src$='/Japan.gif']").is_some() {
                path = Some(link.attr("href")?);
                break;
            }
        }
        let Some(path) = path else { continue };
        let url = port_support::absolute(&format!("{BASE}/publications/"), &path)?;
        if !allowed_image_host(url.host_str().unwrap_or("")) || url.fragment().is_some() {
            continue;
        }
        let id = url
            .path()
            .strip_prefix("/publications/")
            .and_then(|s| s.split('/').next())
            .ok_or("parse_error")?;
        let root = volume_url(id)?;
        let para = card.require("div#card p")?;
        let title = para.require("a[href]")?.text()?;
        let author = para
            .text()?
            .split_once("Author")
            .and_then(|(_, s)| s.split_once(if id == HISTORIA { "Date" } else { "Publisher" }))
            .map(|(s, _)| s.trim().trim_start_matches(':').trim().to_string())
            .ok_or("parse_error")?;
        // The catalogue sometimes illustrates a Japanese entry with an English edition.
        // All volume info pages identify pages/cover.jpg as their own printed cover.
        let cover_url = if id == HISTORIA {
            let thumb = card.require("div#thumb img")?.attr("src")?;
            port_support::absolute(&format!("{BASE}/publications/"), &thumb)?.to_string()
        } else {
            format!("{root}pages/cover.jpg")
        };
        let group = if id.starts_with("guide_") {
            "guides"
        } else if id == HISTORIA {
            "excerpts"
        } else {
            "manga"
        };
        volumes.push(Volume {
            id: id.into(),
            title,
            author,
            cover_url,
            group,
        });
    }
    if volumes.is_empty() {
        return Err("parse_error");
    }
    Ok(volumes)
}
fn row(book: &Volume) -> Result<Value> {
    let mut row = item(&book.id, &book.title, &book.cover_url);
    row["authors"] = json!([book.author]);
    row["url"] = json!(format!("{}index.html", volume_url(&book.id)?));
    Ok(row)
}
fn listings(r: &[u8]) -> Result<Value> {
    let mut groups = vec![];
    for id in ["manga", "guides", "excerpts"] {
        groups.push(json!({"id":id,"name":label(r,&format!("listing.{id}"))?,"supportsPaging":false,"supportsFilters":false}));
    }
    Ok(json!({"listings":groups}))
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? != 1 {
        return Ok(list_out(vec![], None));
    }
    let group = v["args"]["listingId"].as_str().unwrap_or("manga");
    let q = v["args"]["query"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if !search && !["manga", "guides", "excerpts"].contains(&group) {
        return Err("invalid_request");
    }
    let mut rows = vec![];
    for b in catalogue()? {
        if if search {
            b.title.to_lowercase().contains(&q) || b.author.to_lowercase().contains(&q)
        } else {
            b.group == group
        } {
            rows.push(row(&b)?)
        }
    }
    Ok(list_out(rows, None))
}
fn volume(id: &str) -> Result<Volume> {
    catalogue()?
        .into_iter()
        .find(|b| b.id == id)
        .ok_or("not_found")
}
fn details(v: &Value) -> Result<Value> {
    let b = volume(args_id(v, "mangaId")?)?;
    let doc = document(&format!("{}index.html", volume_url(&b.id)?))?;
    let mut lines = vec![];
    for n in doc.all("#info p, #contrib p")? {
        let t = n.text()?;
        if !t.is_empty() {
            lines.push(t)
        }
    }
    if lines.is_empty() {
        return Err("parse_error");
    }
    let mut data = row(&b)?;
    if b.id == HISTORIA {
        lines.insert(0, "Skyward Sword Prequel — 公開抜粋 (1–4)".into())
    }
    data["description"] = json!(lines.join("\n"));
    Ok(data)
}
fn chapters(v: &Value) -> Result<Vec<C>> {
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let b = volume(args_id(v, "mangaId")?)?;
    let path = if b.id == HISTORIA {
        "017.html"
    } else {
        "index.html"
    };
    Ok(vec![C {
        url: format!("{}{path}", volume_url(&b.id)?),
        title: format!("{} — {}", b.title, b.author),
        id: b.id,
        order: 1,
    }])
}
// Apache also lists layout assets and, occasionally, blank PNG duplicates.
fn file_key(file: &str) -> Option<(u8, u32, &str, bool)> {
    let (stem, ext) = file.rsplit_once('.')?;
    if !matches!(ext, "jpg" | "jpeg" | "gif" | "png") {
        return None;
    }
    if stem == "cover" {
        return Some((0, 0, "", false));
    }
    if stem == "back" {
        return Some((2, 0, "", false));
    }
    let digits = stem.bytes().take_while(u8::is_ascii_digit).count();
    let (number, suffix) = stem.split_at(digits);
    if !suffix.bytes().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((1, number.parse().ok()?, suffix, ext == "png"))
}
fn reader(id: &str) -> Result<Vec<Value>> {
    let b = volume(id)?;
    let root = volume_url(&b.id)?;
    let mut files = vec![];
    if id == HISTORIA {
        // The Manga section of page_selection.html links only spreads 017 and 019.
        // Their four original Japanese files are independent of the book's art previews.
        files
            .extend(["manga_1.jpg", "manga_2.jpg", "manga_3.jpg", "manga_4.jpg"].map(String::from));
    } else {
        let directory = document(&format!("{root}pages/"))?;
        for a in directory.all("a[href]")? {
            let name = a.attr("href")?;
            if file_key(&name).is_some() {
                files.push(name)
            }
        }
        files.sort_by(|a, b| file_key(a).cmp(&file_key(b)));
        files.dedup_by(|a, b| a.split('.').next() == b.split('.').next());
        if !files.iter().any(|f| f.as_bytes()[0].is_ascii_digit()) {
            return Err("chapter_unavailable");
        }
    }
    Ok(files
        .iter()
        .enumerate()
        .map(|(i, f)| page_value(id, f, i, &format!("{root}pages/{f}")))
        .collect())
}
fn image_request(v: &Value) -> Result<Value> {
    let u = image_url(args_id(v, "url")?)?;
    if !u.path().starts_with("/publications/")
        || !matches!(
            u.path().rsplit('.').next(),
            Some("jpg" | "jpeg" | "png" | "gif")
        )
    {
        return Err("invalid_request");
    }
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
