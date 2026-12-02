const CATALOG: &str = "https://chafumi.com/contents.html";
const READER: &str = "https://chafumi.com/viewer.html";
const AUTHOR: &str = "茶文湯治";

fn allowed_image_host(host: &str) -> bool {
    host == "chafumi.com"
}

fn picture(raw: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, raw)?;
    let u = image_url(u.as_str())?;
    if (u.path().starts_with("/chafumi/manga/") || u.path().starts_with("/img/"))
        && u.query().is_none()
        && u.fragment().is_none()
        && is_picture(&u)
    {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut catalogue = listing(r, "works", "listing.works")?;
    catalogue["supportsPaging"] = json!(false);
    Ok(json!({"listings":[catalogue]}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[], "useSearchForFilters":false}))
}

fn work_id(card: &Node) -> Result<String> {
    let raw = card.require("input[type=checkbox][id]")?.attr("id")?;
    let id = raw
        .strip_prefix("toggle_")
        .filter(|s| valid_id(s))
        .ok_or("parse_error")?;
    Ok(id.to_string())
}

fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn works(root: &Node) -> Result<Vec<(String, Node)>> {
    let mut rows = Vec::new();
    for card in root.all("div#manga_contents")? {
        if card.one("p.manga_text2 a[onclick]").is_some() {
            rows.push((work_id(&card)?, card));
        }
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn indexed_work(id: &str, card: &Node) -> Result<Value> {
    let label = card.require(".manga_title label")?;
    let title = label.text()?;
    let first_chapter = card.require("p.manga_text2 a[onclick] img[src]")?;
    let img = picture(&first_chapter.attr("src")?)?;
    let desc = card.require(".manga_text1")?.text()?;
    let mut row = item(id, &title, img.as_str());
    row["url"] = json!(CATALOG);
    row["description"] = json!(desc.as_str());
    row["authors"] = json!([AUTHOR]);
    if desc.contains("完結") {
        row["status"] = json!("completed");
    }
    Ok(row)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? > 1 {
        return Ok(list_out(Vec::new(), None));
    }
    let args = &v["args"];
    if !search && args["listingId"].as_str().is_some_and(|id| id != "works") {
        return Err("invalid_request");
    }
    let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
    let root = Node::parse(&http(CATALOG)?)?;
    let mut rows = Vec::new();
    for (id, card) in works(&root)? {
        let row = indexed_work(&id, &card)?;
        if !search
            || row["title"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains(&query)
            || AUTHOR.contains(&query)
        {
            rows.push(row);
        }
    }
    Ok(list_out(rows, None))
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let root = Node::parse(&http(CATALOG)?)?;
    let (_, card) = works(&root)?
        .into_iter()
        .find(|(key, _)| key == id)
        .ok_or("not_found")?;
    indexed_work(id, &card)
}

fn assignment<'a>(block: &'a str, name: &str) -> Result<&'a str> {
    block
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .and_then(|(_, v)| v.trim().strip_suffix(';'))
        .ok_or("parse_error")
}

struct Span {
    folder: String,
    first: usize,
    last: usize,
}

fn span(viewer: &str, episode: &str) -> Result<Span> {
    if !valid_id(episode) {
        return Err("invalid_request");
    }
    let branch = viewer
        .split("if( window_name == \"")
        .skip(1)
        .find_map(|branch| {
            let (id, tail) = branch.split_once('"')?;
            (id == episode).then_some(tail)
        })
        .and_then(|tail| tail.split_once('}').map(|(block, _)| block))
        .ok_or("chapter_unavailable")?;
    let path = assignment(branch, "manga_url")?
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .ok_or("parse_error")?;
    let folder = port_support::absolute(BASE, path)?;
    let work = episode.rsplit_once('_').ok_or("parse_error")?.0;
    let expected = format!("/chafumi/manga/{work}/{episode}/");
    if folder.path() != expected
        || folder.host_str() != Some("chafumi.com")
        || folder.scheme() != "https"
        || folder.port().is_some()
        || folder.query().is_some()
        || folder.fragment().is_some()
    {
        return Err("parse_error");
    }
    let first: usize = assignment(branch, "manga_first_page")?
        .parse()
        .map_err(|_| "parse_error")?;
    let last: usize = assignment(branch, "manga_last_page")?
        .parse()
        .map_err(|_| "parse_error")?;
    if first == 0 || last < first || last > 999 {
        return Err("parse_error");
    }
    Ok(Span {
        folder: folder.to_string(),
        first,
        last,
    })
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let root = Node::parse(&http(CATALOG)?)?;
    let (_, card) = works(&root)?
        .into_iter()
        .find(|(key, _)| key == id)
        .ok_or("not_found")?;
    let viewer = http(READER)?;
    let prefix = format!("{id}_");
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for anchor in card.all("p.manga_text2 a[onclick]")? {
        let raw = anchor.attr("onclick")?;
        let (_, tail) = raw
            .split_once("\"./viewer.html\", \"")
            .ok_or("parse_error")?;
        let (episode, _) = tail.split_once('"').ok_or("parse_error")?;
        if !episode.starts_with(&prefix) || !seen.insert(episode.to_string()) {
            continue;
        }
        let span = span(&viewer, episode)?;
        let label = anchor.text()?;
        let title = label
            .split_once('[')
            .map_or(label.as_str(), |(title, _)| title)
            .trim()
            .to_string();
        rows.push(C {
            id: episode.to_string(),
            title,
            url: CATALOG.to_string(),
            order: rows.len(),
            count: Some(span.last - span.first + 1),
        });
    }
    Ok(rows)
}

fn reader(id: &str) -> Result<Vec<Value>> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let span = span(&http(READER)?, id)?;
    let mut rows = Vec::new();
    for (index, number) in (span.first..=span.last).enumerate() {
        let url = picture(&format!("{}{:03}.jpg", span.folder, number))?;
        rows.push(page_value(id, &number.to_string(), index, url.as_str()));
    }
    Ok(rows)
}
