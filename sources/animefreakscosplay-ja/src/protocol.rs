const HOST: &str = "times.abema.tv";
const CDN: &str = "times-abema.ismcdn.jp";
const ARCHIVE: &str = "/anime/cosplay";
const SEARCH_PAGES: usize = 5;

fn allowed_image_host(host: &str) -> bool {
    host == CDN
}

fn site(raw: &str) -> Result<Url> {
    let url = port_support::absolute(BASE, raw)?;
    if url.scheme() == "https"
        && url.host_str() == Some(HOST)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
    {
        Ok(url)
    } else {
        Err("invalid_request")
    }
}

fn key<'a>(id: &'a str, prefix: &str) -> Result<&'a str> {
    let key = id.strip_prefix(prefix).ok_or("invalid_request")?;
    if !(1..=12).contains(&key.len()) || !key.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_request");
    }
    Ok(key)
}

fn picture(raw: &str) -> Result<Url> {
    let url = image_url(raw)?;
    if !url.path().starts_with("/mwimgs/") || url.fragment().is_some() || !is_picture(&url) {
        return Err("invalid_request");
    }
    Ok(url)
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"latest","listing.latest")?]}))
}

fn filters(_: &[u8]) -> Result<Value> {
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}

fn archive(page: usize) -> Result<(Vec<Value>, bool)> {
    let mut url = site(ARCHIVE)?;
    if page > 1 {
        url.query_pairs_mut().append_pair("page", &page.to_string());
    }
    let html = match http(url.as_str()) {
        Err("not_found") if page > 1 => return Ok((Vec::new(), false)),
        x => x?,
    };
    let doc = Node::parse(&html)?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for a in doc.all("a.c-list-category__link[href]")? {
        let Ok(url) = a.attr("href").and_then(|u| site(&u)) else {
            continue;
        };
        let Ok(key) = key(url.path(), "/articles/-/") else {
            continue;
        };
        let Some(title) = a
            .one(".c-list-category__subject")
            .and_then(|n| n.text().ok())
        else {
            continue;
        };
        if title.is_empty() || !seen.insert(key.to_string()) {
            continue;
        }
        let cover = a
            .one(".c-list-category__img img")
            .and_then(|n| n.attr("data-src").ok().or_else(|| n.attr("src").ok()))
            .and_then(|u| picture(&u).ok());
        let mut row = item(
            &format!("af:{key}"),
            &title,
            cover.as_ref().map_or("", Url::as_str),
        );
        row["url"] = json!(url.as_str());
        row["status"] = json!("completed");
        out.push(row);
    }
    let next = doc
        .one(".pagination__list-item--next a[href]")
        .and_then(|n| {
            let url = site(&n.attr("href").ok()?).ok()?;
            if url.path() != ARCHIVE {
                return None;
            }
            url.query_pairs()
                .find(|(n, _)| n == "page")?
                .1
                .parse::<usize>()
                .ok()
        })
        == Some(page + 1);
    Ok((out, next))
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    if !search && args["listingId"].as_str().unwrap_or("latest") != "latest" {
        return Err("invalid_request");
    }
    let query = args["query"].as_str().unwrap_or("").trim();
    if query.len() > 256 {
        return Err("invalid_request");
    }
    if !search || query.is_empty() {
        let (rows, more) = archive(page)?;
        return Ok(list_out(rows, more.then_some(page + 1)));
    }
    if page > 1 {
        return Ok(list_out(Vec::new(), None));
    }
    // The publisher's global search does not expose a scoped Cosplay request.
    // Search a bounded prefix of the real Cosplay archive without crossing topics.
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    let q = query.to_lowercase();
    for p in 1..=SEARCH_PAGES {
        let (cards, more) = archive(p)?;
        rows.extend(cards.into_iter().filter(|x| {
            x["title"]
                .as_str()
                .is_some_and(|t| t.to_lowercase().contains(&q))
                && x["id"]
                    .as_str()
                    .is_some_and(|id| seen.insert(id.to_string()))
        }));
        if !more {
            break;
        }
    }
    Ok(list_out(rows, None))
}

struct Gallery {
    url: Url,
    title: String,
    description: String,
    pages: Vec<Url>,
}

fn gallery(k: &str) -> Result<Gallery> {
    let url = site(&format!("/articles/photo/{k}"))?;
    let html = http(url.as_str())?;
    let tail = html
        .split_once("window.GALLERY.photos =")
        .ok_or("chapter_unavailable")?
        .1
        .trim_start();
    let photos = serde_json::Deserializer::from_str(tail)
        .into_iter::<Value>()
        .next()
        .ok_or("parse_error")?
        .map_err(|_| "parse_error")?;
    let mut seen = BTreeSet::new();
    let pages: Vec<_> = photos
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|p| {
            p["imgx2"]
                .as_str()
                .and_then(|u| picture(u).ok())
                .or_else(|| p["imgx1"].as_str().and_then(|u| picture(u).ok()))
        })
        .filter(|u| seen.insert(u.as_str().to_string()))
        .collect();
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    let doc = Node::parse(&html)?;
    let text = doc.require(".article-header__title")?.text()?;
    let title = text.strip_prefix("【写真・画像】").unwrap_or(&text);
    let title = title.strip_suffix(" 1枚目").unwrap_or(title).to_string();
    let description = doc
        .one("meta[property='og:description']")
        .and_then(|n| n.attr("content").ok())
        .unwrap_or_default();
    Ok(Gallery {
        url,
        title,
        description,
        pages,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let g = gallery(key(id, "af:")?)?;
    let mut row = item(id, &g.title, g.pages[0].as_str());
    row["url"] = json!(g.url.as_str());
    row["description"] = json!(g.description);
    row["status"] = json!("completed");
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let k = key(args_id(v, "mangaId")?, "af:")?;
    let g = gallery(k)?;
    Ok(alloc::vec![C {
        id: format!("afg:{k}"),
        title: g.title,
        url: g.url.into(),
        order: 0,
        count: Some(g.pages.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let g = gallery(key(id, "afg:")?)?;
    Ok(g.pages
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"method":"GET","headers":image_headers()}))
}
