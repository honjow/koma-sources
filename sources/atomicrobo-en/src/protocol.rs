const ARCHIVE: &str = "https://www.atomic-robo.com/comic/archive";
const AUTHORS: &[&str] = &["Brian Clevinger", "Scott Wegener"];
const WORK_PREFIX: &str = "ar-v:";
const CHAPTER_PREFIX: &str = "ar-ch:";
const LIST_SIZE: usize = 9;

fn allowed_image_host(host: &str) -> bool {
    host == "www.atomic-robo.com"
}

fn comic_key(path: &str) -> Option<&str> {
    let key = path.strip_prefix("/atomicrobo/")?.trim_end_matches('/');
    valid_slug(key).then_some(key)
}

fn key_from_link(link: &str) -> Option<String> {
    // The jump menu stores paths relative to the site root.
    let url = port_support::absolute(BASE, link).ok()?;
    let url = image_url(url.as_str()).ok()?;
    comic_key(url.path()).map(String::from)
}

fn article(key: &str) -> String {
    format!("{BASE}/atomicrobo/{key}")
}

fn volume_number(key: &str) -> Option<u16> {
    let (volume, issue) = key.strip_prefix('v').unwrap_or(key).split_once("ch")?;
    if !issue.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    volume.parse::<u16>().ok().filter(|n| *n > 0)
}

struct Issue {
    title: String,
    key: String,
    boundary: usize,
}

struct Volume {
    number: u16,
    title: String,
    cover: String,
    issues: Vec<Issue>,
}

struct Archive {
    volumes: Vec<Volume>,
    starts: Vec<String>,
}

fn read_archive(doc: &Node) -> Result<Archive> {
    let mut volumes: Vec<Volume> = vec![];
    let mut starts = vec![];
    let mut parent = String::new();
    let mut first = false;
    let mut numbered = false;
    for row in doc.all(".cc-storyline-contain")? {
        let Some(heading) = row.one(".cc-storyline-header") else {
            continue;
        };
        let heading_is_parent = row.attr("style")?.trim() == "margin-left:0px";
        if heading_is_parent {
            parent = heading.text()?;
            first = true;
            numbered = false;
        }
        let Some(link) = heading.one("a[href]") else {
            continue;
        };
        let key = key_from_link(&link.attr("href")?).ok_or("parse_error")?;
        let boundary = starts.len();
        // Standalone and side-story headings still bound adjacent issues in the jump menu.
        starts.push(key.clone());
        if first {
            first = false;
            if let Some(number) = volume_number(&key).filter(|_| !heading_is_parent) {
                if volumes.last().is_some_and(|v| v.number >= number) {
                    return Err("parse_error");
                }
                let cover = row
                    .one(".cc-storyline-thumb img[src]")
                    .and_then(|img| img.attr("src").ok())
                    .and_then(|src| port_support::absolute(ARCHIVE, &src).ok())
                    .and_then(|src| image_url(src.as_str()).ok())
                    .filter(is_picture)
                    .map_or_else(String::new, |url| url.to_string());
                volumes.push(Volume {
                    number,
                    title: parent.clone(),
                    cover,
                    issues: vec![],
                });
                numbered = true;
            }
        }
        if numbered {
            let volume = volumes.last_mut().ok_or("parse_error")?;
            volume.issues.push(Issue {
                title: link.text()?,
                key,
                boundary,
            });
        }
    }
    if volumes.is_empty() {
        return Err("parse_error");
    }
    Ok(Archive { volumes, starts })
}

fn archive() -> Result<Archive> {
    read_archive(&document(ARCHIVE)?)
}

fn ordered_pages(doc: &Node) -> Result<Vec<String>> {
    let mut seen = alloc::collections::BTreeSet::new();
    let mut pages = vec![];
    for option in doc.all("select[name=comic] option[value]")? {
        if let Some(key) = option
            .attr_bounded("value", 512)
            .ok()
            .and_then(|s| key_from_link(&s))
        {
            if seen.insert(key.clone()) {
                pages.push(key);
            }
        }
    }
    Ok(pages)
}

fn status(volume: &Volume, latest: u16) -> &str {
    if volume.number == latest {
        "ongoing"
    } else {
        "completed"
    }
}

fn work(archive: &Archive, volume: &Volume) -> Value {
    let id = format!("{WORK_PREFIX}{}", volume.number);
    let title = format!("{NAME}: {}", volume.title);
    let mut row = item(&id, &title, &volume.cover);
    row["authors"] = json!(AUTHORS);
    row["tags"] = json!(["Science fiction", "Adventure"]);
    row["description"] = json!(format!(
        "Volume {}: {}. {}",
        volume.number, volume.title, DESCRIPTION
    ));
    row["status"] = json!(status(
        volume,
        archive.volumes.last().map_or(0, |last| last.number)
    ));
    row["url"] = json!(article(&volume.issues[0].key));
    row
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        {"id":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false},
        {"id":"archive","name":label(r,"listing.archive")?,"supportsPaging":true,"supportsFilters":false}
    ]}))
}

const STATES: &[(&str, &str)] = &[
    ("", "filter.all"),
    ("ongoing", "status.ongoing"),
    ("completed", "status.completed"),
];
const SORTS: &[(&str, &str)] = &[("", "sort.desc"), ("asc", "sort.asc")];

fn select(r: &[u8], id: &str, name: &str, entries: &[(&str, &str)]) -> Result<Value> {
    let choices = entries
        .iter()
        .map(|(value, key)| Ok(json!({"value":value,"label":label(r,key)?})))
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"id":id,"type":"select","scope":"search","name":label(r,name)?,"default":"","options":choices}),
    )
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut data = json!({"filters":[select(r,"status","filter.status",STATES)?,select(r,"sort","filter.sort",SORTS)?]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        data["useSearchForFilters"] = json!(true);
    }
    Ok(data)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let args = &v["args"];
    let (query, state, oldest) = if search {
        (
            args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            port_support::filter(args, "status", STATES)?,
            port_support::filter(args, "sort", SORTS)? == "asc",
        )
    } else {
        (
            String::new(),
            "",
            match args["listingId"].as_str().unwrap_or("latest") {
                "latest" => false,
                "archive" => true,
                _ => return Err("invalid_request"),
            },
        )
    };
    if query.len() > 256 {
        return Err("invalid_request");
    }
    let page = pg(v)?;
    let archive = archive()?;
    let latest = archive.volumes.last().ok_or("parse_error")?.number;
    let mut rows: Vec<_> = archive
        .volumes
        .iter()
        .filter(|volume| {
            (state.is_empty() || status(volume, latest) == state)
                && (query.is_empty()
                    || format!("{NAME} {}", volume.title)
                        .to_lowercase()
                        .contains(&query)
                    || AUTHORS
                        .iter()
                        .any(|author| author.to_lowercase().contains(&query)))
        })
        .collect();
    if !oldest {
        rows.reverse();
    }
    let start = (page - 1) * LIST_SIZE;
    let items = rows
        .iter()
        .skip(start)
        .take(LIST_SIZE)
        .map(|vol| work(&archive, vol))
        .collect();
    Ok(list_out(
        items,
        (rows.len() > start + LIST_SIZE).then_some(page + 1),
    ))
}

fn find_volume(archive: &Archive, number: u16) -> Result<&Volume> {
    archive
        .volumes
        .iter()
        .find(|volume| volume.number == number)
        .ok_or("not_found")
}

fn volume_arg(v: &Value) -> Result<u16> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK_PREFIX)
        .and_then(|s| s.parse().ok())
        .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let number = volume_arg(v)?;
    let archive = archive()?;
    Ok(work(&archive, find_volume(&archive, number)?))
}

fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let number = volume_arg(v)?;
    if pg(v)? > 1 {
        return Ok((vec![], None));
    }
    let archive = archive()?;
    let mut rows: Vec<_> = find_volume(&archive, number)?
        .issues
        .iter()
        .enumerate()
        .map(|(order, issue)| {
            let key = &issue.key;
            C {
                id: format!("{CHAPTER_PREFIX}{number}:{key}"),
                title: issue.title.clone(),
                url: article(key),
                order,
                locked: false,
            }
        })
        .collect();
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => {}
        "desc" => rows.reverse(),
        _ => return Err("invalid_request"),
    }
    Ok((rows, None))
}

fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let chapter = args_id(v, "chapterId")?;
    let (number, key) = chapter
        .strip_prefix(CHAPTER_PREFIX)
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let number = number.parse().map_err(|_| "invalid_request")?;
    let doc = document(ARCHIVE)?;
    let archive = read_archive(&doc)?;
    let issue = find_volume(&archive, number)?
        .issues
        .iter()
        .find(|issue| issue.key == key)
        .ok_or("not_found")?;
    let pages = ordered_pages(&doc)?;
    let start = pages.iter().position(|p| p == key).ok_or("parse_error")?;
    let end = match archive.starts.get(issue.boundary + 1) {
        Some(next) => pages
            .iter()
            .position(|p| p == next)
            .filter(|end| *end > start)
            .ok_or("parse_error")?,
        None => pages.len(),
    };
    Ok(pages[start..end]
        .iter()
        .enumerate()
        .map(|(i, key)| page_value(chapter, i, &format!("{}#koma-page", article(key))))
        .collect())
}

fn is_picture(url: &Url) -> bool {
    let file = url
        .path()
        .strip_prefix("/comics/")
        .or_else(|| url.path().strip_prefix("/comicsthumbs/"));
    url.fragment().is_none()
        && file.is_some_and(|file| {
            !file.contains('/')
                && file.rsplit_once('.').is_some_and(|(_, ext)| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp" | "gif"
                    )
                })
        })
}

fn image_request(v: &Value) -> Result<Value> {
    let mut url = image_url(args_id(v, "url")?)?;
    if url.fragment() == Some("koma-page")
        && url.query().is_none()
        && comic_key(url.path()).is_some()
    {
        url.set_fragment(None);
        let src = document(url.as_str())?
            .one("#cc-comicbody img#cc-comic[src]")
            .ok_or("chapter_unavailable")?
            .attr("src")?;
        url = image_url(port_support::absolute(url.as_str(), &src)?.as_str())?;
    }
    if !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
