const ARCHIVE: &str = "https://a-i-manga.com/zh/comics";
const WORK: &str = "https://a-i-manga.com/zh/work/";
const PAGE_SIZE: usize = 12;

struct Comic {
    id: String,
    title: String,
    author: String,
    cover: Url,
}

fn allowed_image_host(host: &str) -> bool {
    host == "images.a-i-manga.com"
}

fn picture(raw: &str) -> Result<Url> {
    let u = image_url(raw)?;
    if u.fragment().is_some()
        || !is_picture(&u)
        || !["/comics/", "/thumbnails/", "/translations/"]
            .iter()
            .any(|prefix| u.path().starts_with(prefix))
    {
        return Err("invalid_request");
    }
    Ok(u)
}

fn valid_id(id: &str) -> bool {
    id.len() == 8 && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn catalog() -> Result<Vec<Comic>> {
    let dom = Node::parse(&http(ARCHIVE)?)?;
    let mut comics = Vec::new();
    let mut seen = BTreeSet::new();
    for card in dom.all("main a[href^='/zh/work/']")? {
        let (Some(title), Some(img)) = (card.one("h3"), card.one("img[src]")) else {
            continue;
        };
        let href = card.attr("href")?;
        let id = href
            .strip_prefix("/zh/work/")
            .filter(|id| valid_id(id))
            .ok_or("parse_error")?;
        if seen.insert(id.to_string()) {
            comics.push(Comic {
                id: id.into(),
                title: title.text()?,
                author: card.require("p")?.text()?,
                cover: picture(&img.attr("src")?)?,
            });
        }
    }
    if comics.is_empty() {
        Err("parse_error")
    } else {
        Ok(comics)
    }
}

fn project(c: &Comic) -> Value {
    let mut out = item(&c.id, &c.title, c.cover.as_str());
    out["url"] = json!(format!("{WORK}{}", c.id));
    out["authors"] = json!([c.author]);
    out
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let original = label(r, "filter.original")?;
    let reverse = label(r, "filter.reverse")?;
    Ok(search_filters(
        r,
        alloc::vec![port_support::select(
            "order",
            &label(r, "filter.order")?,
            "search",
            &[("", &original), ("reverse", &reverse)]
        )],
    ))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let mut comics = catalog()?;
    if search {
        let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
        comics.retain(|c| {
            c.title.to_lowercase().contains(&q) || c.author.to_lowercase().contains(&q)
        });
        if port_support::filter(args, "order", &[("", ""), ("reverse", "")])? == "reverse" {
            comics.reverse();
        }
    }
    let start = (page - 1) * PAGE_SIZE;
    Ok(list_out(
        comics
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(project)
            .collect(),
        (comics.len() > start + PAGE_SIZE).then_some(page + 1),
    ))
}

fn reader_data(id: &str) -> Result<Value> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let html = http(&format!("{WORK}{id}"))?;
    let mut stream = String::new();
    // Normal server-rendered pages carry the full reader input in Next.js flight
    // chunks. The visible DOM is virtualized and only includes the first pages.
    for chunk in html.split("self.__next_f.push(").skip(1) {
        let Some((script, _)) = chunk.split_once("</script>") else {
            continue;
        };
        let Some(body) = script.trim().strip_suffix(')') else {
            continue;
        };
        let Ok(payload) = serde_json::from_str::<Value>(body) else {
            continue;
        };
        if payload[0].as_u64() == Some(1) {
            if let Some(text) = payload[1].as_str() {
                stream.push_str(text);
            }
        }
    }
    for line in stream
        .lines()
        .filter(|line| line.contains("\"initialComic\""))
    {
        let Some((_, record)) = line.split_once(':') else {
            continue;
        };
        let Ok(mut node) = serde_json::from_str::<Value>(record) else {
            continue;
        };
        if node[3]["comicId"].as_str() == Some(id) && node[3]["forceLang"].as_str() == Some("zh") {
            let comic = node[3]["initialComic"].take();
            if comic["shortId"].as_str() != Some(id) || comic["isPublished"].as_bool() != Some(true)
            {
                return Err("chapter_unavailable");
            }
            if comic["isR18"].as_bool() != Some(false) {
                return Err("chapter_unavailable");
            }
            return Ok(comic);
        }
    }
    Err("parse_error")
}

fn read_pages(comic: &Value) -> Result<Vec<(&str, Url)>> {
    let rows = comic["pages"]
        .as_array()
        .filter(|p| !p.is_empty())
        .ok_or("chapter_unavailable")?;
    let mut ordered: Vec<_> = rows.iter().collect();
    ordered.sort_by_key(|r| r["pageNumber"].as_u64());
    let mut seen = BTreeSet::new();
    ordered
        .into_iter()
        .enumerate()
        .map(|(n, p)| {
            if p["pageNumber"].as_u64() != Some(n as u64) {
                return Err("parse_error");
            }
            let key = p["id"]
                .as_str()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
                .ok_or("parse_error")?;
            let image = if comic["lang"].as_str() == Some("zh") {
                p["imageUrl"].as_str()
            } else {
                p["pageTranslations"]
                    .as_array()
                    .and_then(|editions| {
                        editions.iter().find(|edition| {
                            edition["lang"].as_str() == Some("zh")
                                && edition["sourceRevision"] == p["sourceRevision"]
                        })
                    })
                    .and_then(|edition| edition["imageUrl"].as_str())
            };
            let u = picture(image.ok_or("chapter_unavailable")?)?;
            if !seen.insert(u.clone()) {
                return Err("parse_error");
            }
            Ok((key, u))
        })
        .collect()
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let comic = reader_data(id)?;
    let cover = picture(comic["thumbnailUrl"].as_str().ok_or("parse_error")?)?;
    let mut out = project(&Comic {
        id: id.into(),
        title: comic["title"].as_str().ok_or("parse_error")?.into(),
        author: comic["user"]["name"].as_str().unwrap_or("").into(),
        cover,
    });
    if let Some(text) = comic["description"].as_str() {
        out["description"] = json!(text);
    }
    Ok(out)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let comic = reader_data(id)?;
    let pages = read_pages(&comic)?;
    Ok(alloc::vec![C {
        id: format!("work:{id}"),
        title: comic["title"].as_str().ok_or("parse_error")?.into(),
        url: format!("{WORK}{id}"),
        order: 0,
        count: Some(pages.len())
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter.strip_prefix("work:").ok_or("invalid_request")?;
    let comic = reader_data(id)?;
    Ok(read_pages(&comic)?
        .iter()
        .enumerate()
        .map(|(n, (key, url))| page_value(chapter, key, n, url.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
