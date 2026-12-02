const LISTINGS: &[&str] = &["archive", "latest"];
const CATALOG: &str = "https://www.girlgeniusonline.com/comic.php";
const COVER: &str = "https://www.girlgeniusonline.com/ggmain/strips/ggmain20021104.jpg";
const VOLUMES_PER_PAGE: usize = 12;
const MAX_SCENE_PAGES: usize = 256;

struct Scene {
    date: String,
    title: String,
}

struct Volume {
    start: String,
    title: String,
    scenes: Vec<Scene>,
}

struct Archive {
    volumes: Vec<Volume>,
    latest: String,
}

fn valid_date(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|b| b.is_ascii_digit())
}

fn comic_url(date: &str) -> String {
    format!("{CATALOG}?date={date}")
}

fn bookmark(doc: &Node) -> Result<String> {
    let href = doc.require("#savebookmark")?.attr("href")?;
    href.trim()
        .strip_prefix("javascript:setPage(")
        .and_then(|value| value.strip_suffix(");"))
        .filter(|date| valid_date(date))
        .map(String::from)
        .ok_or("parse_error")
}

fn get_comic(url: &str) -> Result<String> {
    // A transient transport failure on one navigation hop should not discard the
    // entire scene. Retry only this anonymous HTTPS GET, once.
    match port_support::get(url) {
        Err("network_error") => port_support::get(url),
        result => result,
    }
}

fn archive() -> Result<Archive> {
    let doc = Node::parse(&get_comic(CATALOG)?)?;
    let latest = bookmark(&doc)?;
    let mut volumes = BTreeMap::new();
    let mut scenes = BTreeMap::new();
    for option in doc.all("select[name=date] option")? {
        let date = option.attr("value")?;
        let title = option.text()?;
        // One option splits the title at its comma and puts the suffix in
        // the value. The embedded date is a real page and navigation target.
        let (date, title) = if date == "the Non-Musical. 20210331" && title == "Cats" {
            (
                String::from("20210331"),
                String::from("Cats, the Non-Musical."),
            )
        } else {
            (date, title)
        };
        if !valid_date(&date) || date > latest {
            continue;
        }
        // The official 2025-04-12 option points to "Error: no comic".
        // The real navigation and selected scene keep April 14 under Drink Your Tea.
        if title.is_empty() || (date == "20250412" && title == "Get Outta Town, You") {
            continue;
        }
        if title.starts_with("---") && title.ends_with("---") {
            let title = title.trim_matches('-').trim();
            if title.to_ascii_lowercase().starts_with("volume ") {
                volumes.insert(date.clone(), title.to_string());
            } else if title.eq_ignore_ascii_case("Jump to a Scene") {
                continue;
            }
            // Volume or special-story headings can be real pages. Preserve them
            // unless a named scene points at the same date.
            scenes.entry(date).or_insert((title.to_string(), true));
            continue;
        }
        scenes
            .entry(date)
            .and_modify(|(existing, heading)| {
                if *heading {
                    *existing = title.clone();
                    *heading = false;
                }
            })
            .or_insert((title, false));
    }
    let mut volumes: Vec<_> = volumes
        .into_iter()
        .map(|(start, title)| Volume {
            start,
            title,
            scenes: vec![],
        })
        .collect();
    if volumes.first().map(|v| v.start.as_str()) != scenes.keys().next().map(String::as_str)
        || volumes.is_empty()
    {
        return Err("parse_error");
    }
    // The select includes duplicate dates and several options out of order.
    // Assign by publication date and use #topnext to verify actual page adjacency.
    for (date, (title, _)) in scenes {
        let position = volumes.partition_point(|volume| volume.start <= date) - 1;
        volumes[position].scenes.push(Scene { date, title });
    }
    Ok(Archive { volumes, latest })
}

fn volume_id(volume: &Volume) -> String {
    format!("volume:{}", volume.start)
}

fn volume_card(volume: &Volume) -> Value {
    let mut value = card(
        &volume_id(volume),
        &format!("{NAME} · {}", volume.title),
        Some(COVER),
        &comic_url(&volume.start),
    );
    value["authors"] = json!(["Phil Foglio", "Kaja Foglio"]);
    value["description"] = json!(DESCRIPTION);
    value["subtitle"] = json!(volume.scenes.last().map(|scene| scene.title.as_str()));
    value
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = cursor(v)?;
    let (listing, q) = if search {
        let q = query(v)?.to_lowercase();
        if q.is_empty() {
            return Ok(port_support::items(vec![], None));
        }
        ("archive", q)
    } else {
        let listing = arg(v, "listingId")?;
        if !LISTINGS.contains(&listing) {
            return Err("invalid_request");
        }
        (listing, String::new())
    };
    let archive = archive()?;
    if listing == "latest" {
        return Ok(port_support::items(
            archive
                .volumes
                .last()
                .filter(|_| page == 1)
                .map(volume_card)
                .into_iter()
                .collect(),
            None,
        ));
    }
    let mut matches: Vec<_> = archive
        .volumes
        .iter()
        .filter(|vol| {
            !search
                || format!("{NAME} {}", vol.title).to_lowercase().contains(&q)
                || vol
                    .scenes
                    .iter()
                    .any(|scene| scene.title.to_lowercase().contains(&q))
        })
        .skip((page - 1) * VOLUMES_PER_PAGE)
        .take(VOLUMES_PER_PAGE + 1)
        .map(volume_card)
        .collect();
    let next = (matches.len() > VOLUMES_PER_PAGE).then_some(page + 1);
    matches.truncate(VOLUMES_PER_PAGE);
    Ok(port_support::items(matches, next))
}

fn find_volume<'a>(archive: &'a Archive, id: &str) -> Result<&'a Volume> {
    let date = id
        .strip_prefix("volume:")
        .filter(|v| valid_date(v))
        .ok_or("invalid_request")?;
    archive
        .volumes
        .iter()
        .find(|v| v.start == date)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    let archive = archive()?;
    Ok(volume_card(find_volume(&archive, arg(v, "mangaId")?)?))
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let archive = archive()?;
    let volume = find_volume(&archive, id)?;
    Ok(volume
        .scenes
        .iter()
        .enumerate()
        .map(|(i, scene)| Episode {
            id: format!("scene:{}", scene.date),
            title: scene.title.clone(),
            url: comic_url(&scene.date),
            number: Some(i + 1),
            pages: None,
            published: Some(format!(
                "{}-{}-{}",
                &scene.date[..4],
                &scene.date[4..6],
                &scene.date[6..]
            )),
        })
        .collect())
}

fn comic_date(raw: &str) -> Result<String> {
    let url = site_url(raw)?;
    if url.path() != "/comic.php" || url.fragment().is_some() {
        return Err("parse_error");
    }
    let mut params = url.query_pairs();
    let value = params
        .next()
        .filter(|(key, value)| key == "date" && valid_date(value))
        .ok_or("parse_error")?
        .1;
    if params.next().is_some() {
        return Err("parse_error");
    }
    Ok(value.into_owned())
}

fn read_page(date: &str) -> Result<Node> {
    let doc = Node::parse(&get_comic(&comic_url(date))?)?;
    if bookmark(&doc)? != date {
        return Err("parse_error");
    }
    Ok(doc)
}

fn pages(v: &Value) -> Result<Value> {
    let chapter = arg(v, "chapterId")?;
    let start = chapter
        .strip_prefix("scene:")
        .filter(|v| valid_date(v))
        .ok_or("invalid_request")?;
    let archive = archive()?;
    let mut scenes = archive.volumes.iter().flat_map(|volume| &volume.scenes);
    scenes
        .find(|scene| scene.date == start)
        .ok_or("not_found")?;
    let boundary = scenes.next().map(|scene| scene.date.as_str());
    let mut date = String::from(start);
    let mut pages = vec![];
    loop {
        if pages.len() >= MAX_SCENE_PAGES {
            return Err("result_too_large");
        }
        // The official index supplies scene starts only. Follow navigation to
        // enumerate page identities; each image is resolved separately on demand.
        let doc = read_page(&date)?;
        pages.push(
            json!({"id":format!("{chapter}:{date}"), "index":pages.len(),
            "image":{"kind":"url", "url":comic_url(&date)}}),
        );
        let Some(next) = doc.one("#topnext") else {
            if boundary.is_none() && date == archive.latest {
                break;
            }
            return Err("parse_error");
        };
        let next = comic_date(&next.attr("href")?)?;
        if next <= date || next > archive.latest || boundary.is_some_and(|end| next.as_str() > end)
        {
            return Err("parse_error");
        }
        if boundary == Some(next.as_str()) {
            break;
        }
        date = next;
    }
    Ok(json!({"chapterId":chapter, "pages":pages}))
}

fn resolve(v: &Value) -> Result<Value> {
    let url = arg(v, "url")?;
    if url == COVER {
        return Ok(json!({"url":COVER, "headers":{"Referer":CATALOG}}));
    }
    let date = comic_date(url)?;
    let id = arg(v, "pageId")?;
    let (start, page) = id
        .strip_prefix("scene:")
        .and_then(|id| id.split_once(':'))
        .ok_or("invalid_request")?;
    if !valid_date(start) || page != date || start > page {
        return Err("invalid_request");
    }
    let doc = read_page(&date)?;
    let mut images = doc.all("#comicbody img[alt=Comic]")?.into_iter();
    let image = images.next().ok_or("chapter_unavailable")?;
    if images.next().is_some() {
        return Err("parse_error");
    }
    let image = site_url(&image.attr("src")?)?;
    if image.path() == "/comic.php" {
        return Err("chapter_unavailable");
    }
    Ok(json!({"url":image.as_str(),"headers":{"Referer":comic_url(&date)}}))
}
