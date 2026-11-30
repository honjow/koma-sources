const SEARCH: &str = "https://search.17173.com/api/search/queryNews";
const GAME_FILTER: &[(&str, &str)] = &[("", "any"), ("tagged", "tagged"), ("untagged", "untagged")];

fn allowed_image_host(host: &str) -> bool {
    host == "i.17173cdn.com"
}

fn listing_url(page: usize) -> String {
    if page == 1 {
        format!("{BASE}/list/cos/index.shtml")
    } else {
        format!("{BASE}/list/cos/index_{}.shtml", page - 1)
    }
}

fn article_id(u: &Url) -> Option<&str> {
    let id = u.path().strip_prefix("/content/")?.strip_suffix(".shtml")?;
    let (date, number) = id.split_once('/')?;
    (u.host_str() == Some("news.17173.com")
        && date.len() == 8
        && number.len() == 9
        && date
            .bytes()
            .chain(number.bytes())
            .all(|b| b.is_ascii_digit()))
    .then_some(id)
}

fn article_url(id: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, &format!("/content/{id}.shtml"))?;
    if article_id(&u) == Some(id) {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn picture(raw: &str) -> Result<Url> {
    let u = image_url(port_support::absolute(BASE, raw)?.as_str())?;
    if is_picture(&u) && u.fragment().is_none() {
        Ok(u)
    } else {
        Err("invalid_request")
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"latest","listing.latest")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        alloc::vec![localized_filter(
            r,
            "game",
            "filter.game",
            &[
                ("", "filter.any"),
                ("tagged", "filter.tagged"),
                ("untagged", "filter.untagged")
            ]
        )?],
    ))
}

fn game_matches(value: &str, tagged: bool) -> bool {
    value.is_empty() || (value == "tagged") == tagged
}

fn cosplay(title: &str, description: &str) -> bool {
    let title = title.to_ascii_lowercase();
    title.contains("cos")
        || title.contains("角色扮演")
        || title.contains("漫展")
        || description.to_ascii_lowercase().contains("cosplay")
}

fn plain(html: &str) -> Result<String> {
    Node::parse(html)?.text().map(|t| t.trim().into())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let query = args["query"].as_str().unwrap_or("").trim();
    let game = if search {
        port_support::filter(args, "game", GAME_FILTER)?
    } else {
        ""
    };
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    if search && !query.is_empty() {
        let mut u = Url::parse(SEARCH).map_err(|_| "internal_error")?;
        u.query_pairs_mut()
            .append_pair("keyword", query)
            .append_pair("pageNo", &page.to_string())
            .append_pair("pageSize", "20");
        let raw = port_support::request(
            u.as_str(),
            "GET",
            json!({
                "Accept":"application/json, text/javascript, */*; q=0.01",
                "X-Requested-With":"XMLHttpRequest","Referer":"https://search.17173.com/","User-Agent":CLIENT
            }),
            None,
        )?;
        let result: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
        if result["result"] != "success" {
            return Err("parse_error");
        }
        let data = &result["data"];
        if let Some(rows) = data["listData"].as_array() {
            for row in rows {
                let title = plain(row["title"].as_str().unwrap_or(""))?;
                let intro = plain(row["introduction"].as_str().unwrap_or(""))?;
                let tagged = row["gameIds"].as_array().is_some_and(|a| !a.is_empty());
                if title.is_empty()
                    || !cosplay(&title, &intro)
                    || !game_matches(game, tagged)
                    || !(title.to_lowercase().contains(&query.to_lowercase())
                        || intro.to_lowercase().contains(&query.to_lowercase()))
                {
                    continue;
                }
                let raw = row["pageUrl"].as_str().unwrap_or("");
                let Ok(u) = Url::parse(raw) else { continue };
                let Some(id) = article_id(&u) else { continue };
                if seen.insert(String::from(id)) {
                    items.push(item(id, &title, ""));
                }
            }
        }
        let next = data["totalPage"]
            .as_u64()
            .filter(|n| *n > page as u64)
            .map(|_| page + 1);
        return Ok(list_out(items, next));
    }
    let body = http(&listing_url(page))?;
    let root = Node::parse(&body)?;
    let list = root.one("ul.adNewsIndexYaoWen").ok_or("parse_error")?;
    for card in list.all("li.item")? {
        let Some(a) = card.one(".tit a") else {
            continue;
        };
        let u = port_support::absolute(BASE, &a.attr("href")?)?;
        let Some(id) = article_id(&u) else { continue };
        let title = a.text()?;
        let tagged = card
            .one("[data-gamecodes]")
            .and_then(|x| x.attr("data-gamecodes").ok())
            .is_some_and(|s| !s.trim().is_empty());
        let title = title.trim();
        if (!title.starts_with(['#', '＃']) && !cosplay(title, ""))
            || !game_matches(game, tagged)
            || !seen.insert(String::from(id))
        {
            continue;
        }
        let thumbnail = card
            .one(".pic img")
            .and_then(|n| n.attr("style").ok())
            .and_then(|s| {
                let image = s.split_once("url(")?.1.split_once(')')?.0;
                picture(image.trim_matches(|c| c == '\'' || c == '"')).ok()
            });
        if let Some(thumbnail) = thumbnail {
            items.push(item(id, title, thumbnail.as_str()));
        }
    }
    Ok(list_out(
        items,
        root.one("li.next a[href]").map(|_| page + 1),
    ))
}

struct Gallery {
    url: Url,
    title: String,
    author: String,
    description: String,
    images: Vec<Url>,
}

fn gallery(id: &str) -> Result<Gallery> {
    let u = article_url(id)?;
    let root = Node::parse(&http(u.as_str())?)?;
    let article = root.require("#article")?;
    let mut urls = Vec::new();
    let mut seen = BTreeSet::new();
    for block in article.all(".article-content .p-image")? {
        let original = block.one("a.article-link-big-image[href]").and_then(|a| {
            let href = a.attr("href").ok()?;
            let viewer = port_support::absolute(BASE, &href).ok()?;
            if viewer.host_str() != Some("newgame.17173.com") || viewer.path() != "/viewpic.htm" {
                return None;
            }
            let url = viewer.query_pairs().find(|(key, _)| key == "url")?.1;
            picture(&url).ok()
        });
        if let Some(url) = original {
            if seen.insert(url.clone()) {
                urls.push(url);
            }
            continue;
        }
        for img in block.all("img")? {
            for attribute in ["data-original", "data-src", "src"] {
                if let Ok(url) = img.attr(attribute).and_then(|s| picture(&s)) {
                    if seen.insert(url.clone()) {
                        urls.push(url);
                    }
                    break;
                }
            }
        }
    }
    if urls.is_empty() {
        return Err("chapter_unavailable");
    }
    let title = text(&article, ".article-title");
    if title.is_empty() {
        return Err("parse_error");
    }
    Ok(Gallery {
        url: u,
        title,
        author: text(&article, ".article-author"),
        description: text(&article, ".article-summary-con"),
        images: urls,
    })
}

fn details(v: &Value) -> Result<Value> {
    let id = args_id(v, "mangaId")?;
    let g = gallery(id)?;
    let mut value = item(id, &g.title, g.images[0].as_str());
    if !g.author.is_empty() {
        value["authors"] = json!([g.author]);
    }
    value["description"] = json!(g.description);
    value["url"] = json!(g.url.as_str());
    value["tags"] = json!(["Cosplay"]);
    value["status"] = json!("completed");
    Ok(value)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = args_id(v, "mangaId")?;
    let g = gallery(id)?;
    Ok(alloc::vec![C {
        id: format!("gallery:{id}"),
        title: g.title,
        url: g.url.into(),
        order: 0,
        count: Some(g.images.len())
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let native = id.strip_prefix("gallery:").ok_or("invalid_request")?;
    Ok(gallery(native)?
        .images
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(id, &i.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?)?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
