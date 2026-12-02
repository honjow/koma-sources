const AUTHOR: &str = "Christy";
const ARCHIVE: &str = "/comic/archive";
struct Story {
    group: String,
    title: String,
    start: String,
    cover_url: String,
}
struct Group {
    id: String,
    title: String,
}
struct Archive {
    doc: Node,
    groups: Vec<Group>,
    stories: Vec<Story>,
}
fn allowed_image_host(host: &str) -> bool {
    Some(host) == BASE.strip_prefix("https://")
}
fn site_url(path: &str) -> Result<Url> {
    image_url(port_support::absolute(BASE, path)?.as_str())
}
fn archive() -> Result<Archive> {
    let doc = document(&format!("{BASE}{ARCHIVE}"))?;
    let mut groups = Vec::new();
    let mut stories = Vec::new();
    for card in doc.all(".cc-storyline-contain")? {
        let heading = card.require(".cc-storyline-header")?;
        let title = heading.text()?;
        let anchor = card.require("a[name]")?.attr("name")?;
        let link = heading.one("a[href]");
        if link.is_none() {
            groups.push(Group {
                id: anchor,
                title: title.clone(),
            });
        }
        if let Some(a) = link {
            let start = site_url(&a.attr("href")?)?;
            let cover_url = site_url(&card.require(".cc-storyline-thumb img")?.attr("src")?)?;
            stories.push(Story {
                group: groups.last().ok_or("parse_error")?.id.clone(),
                title,
                start: start.path().to_string(),
                cover_url: cover_url.to_string(),
            });
        }
    }
    if groups.is_empty() || stories.is_empty() {
        return Err("parse_error");
    }
    Ok(Archive {
        doc,
        groups,
        stories,
    })
}
fn listings(_: &[u8]) -> Result<Value> {
    let groups = archive()?
        .groups
        .into_iter()
        .map(|g| json!({"id":g.id,"name":g.title,"supportsPaging":false,"supportsFilters":false}))
        .collect::<Vec<_>>();
    Ok(json!({"listings":groups}))
}
fn work(a: &Archive, g: &Group) -> Result<Value> {
    let first = a
        .stories
        .iter()
        .find(|s| s.group == g.id)
        .ok_or("parse_error")?;
    let mut row = item(&g.id, &format!("{NAME} — {}", g.title), &first.cover_url);
    row["authors"] = json!([AUTHOR]);
    row["description"] = json!(DESCRIPTION);
    row["url"] = json!(format!("{BASE}{}", first.start));
    Ok(row)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    if pg(v)? != 1 {
        return Ok(list_out(vec![], None));
    }
    let a = archive()?;
    let query = v["args"]["query"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let listing = v["args"]["listingId"].as_str().unwrap_or(&a.groups[0].id);
    if !search && !a.groups.iter().any(|g| g.id == listing) {
        return Err("invalid_request");
    }
    let mut rows = vec![];
    for g in &a.groups {
        let matches = if search {
            [NAME, AUTHOR, &g.title]
                .iter()
                .any(|s| s.to_lowercase().contains(&query))
                || a.stories
                    .iter()
                    .any(|s| s.group == g.id && s.title.to_lowercase().contains(&query))
        } else {
            g.id == listing
        };
        if matches {
            rows.push(work(&a, g)?)
        }
    }
    Ok(list_out(rows, None))
}
fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let a = archive()?;
    work(&a, a.groups.iter().find(|g| g.id == id).ok_or("not_found")?)
}
fn chapters(v: &Value) -> Result<Vec<C>> {
    if pg(v)? != 1 {
        return Ok(vec![]);
    }
    let id = args_id(v, "mangaId")?;
    let rows = archive()?
        .stories
        .into_iter()
        .filter(|s| s.group == id)
        .enumerate()
        .map(|(index, s)| C {
            url: format!("{BASE}{}", s.start),
            id: s.start,
            title: s.title,
            order: index + 1,
        })
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return Err("not_found");
    }
    Ok(rows)
}
fn reader(id: &str) -> Result<Vec<Value>> {
    // Archive option values preserve both the publisher's order and irregular spellings.
    // Keep HTML resolution in image_request so entering a chapter costs one GET.
    let a = archive()?;
    let pos = a
        .stories
        .iter()
        .position(|s| s.start == id)
        .ok_or("not_found")?;
    let boundary = a.stories.get(pos + 1).map(|s| s.start.as_str());
    let mut pages = vec![];
    for option in a.doc.all("select[name=comic] option[value]")? {
        let href = option.attr("value")?;
        if href.is_empty() {
            continue;
        }
        let u = site_url(&href)?;
        if Some(u.path()) == boundary {
            return if pages.is_empty() {
                Err("parse_error")
            } else {
                Ok(pages)
            };
        }
        if u.path() == id || !pages.is_empty() {
            if !u.path().starts_with("/comic/") {
                return Err("parse_error");
            }
            pages.push(page_value(id, u.path(), pages.len(), u.as_str()))
        }
    }
    if boundary.is_some() || pages.is_empty() {
        return Err("parse_error");
    }
    Ok(pages)
}
fn image_request(v: &Value) -> Result<Value> {
    let u = image_url(args_id(v, "url")?)?;
    let image = if u.path().starts_with("/comic/") {
        let doc = document(u.as_str())?;
        let node = doc.require("img#cc-comic[src]")?;
        site_url(&node.attr("src")?)?
    } else {
        u
    };
    if !(image.path().starts_with("/comics/") || image.path().starts_with("/comicsthumbs/")) {
        return Err("invalid_request");
    }
    Ok(json!({"url":image.as_str(),"headers":image_headers()}))
}
