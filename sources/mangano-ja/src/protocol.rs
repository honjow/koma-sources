// The public tag pages expose the same Apollo work list for these tags.
const TAGS: &[(&str, &str, &str)] = &[
    ("daily", "日常", "filter.daily"),
    ("fantasy", "ファンタジー", "filter.fantasy"),
    ("comedy", "コメディ・ギャグ", "listing.comedy"),
    ("romance", "恋愛", "listing.romance"),
    ("essay", "エッセイ", "listing.essay"),
];
const PAGE_SIZE: usize = 10;

fn allowed_image_host(host: &str) -> bool {
    host == "cdn-scissors.manga-no.com"
}

fn picture(s: &str) -> Result<Url> {
    let url = image_url(s)?;
    if !url.path().starts_with("/image/scale/") || url.fragment().is_some() {
        return Err("invalid_request");
    }
    Ok(url)
}

fn manga_id(id: &str) -> Result<&str> {
    if id.len() == 19 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(id)
    } else {
        Err("invalid_request")
    }
}

// The initial Apollo data is public HTML. Preserve raw JSON whitespace so
// descriptions with spaces or line breaks are not altered by HTML extraction.
fn state(url: &str) -> Result<Value> {
    let body = http(url)?;
    let (_, after_id) = body
        .split_once("<script id=\"__NEXT_DATA__\"")
        .ok_or("parse_error")?;
    let (_, body) = after_id.split_once('>').ok_or("parse_error")?;
    let (json, _) = body.split_once("</script>").ok_or("parse_error")?;
    let mut parsed: Value = serde_json::from_str(json).map_err(|_| "parse_error")?;
    let store = parsed["props"]["pageProps"]["initialApolloState"].take();
    if !store.is_object() {
        return Err("parse_error");
    }
    Ok(store)
}

fn resolve<'a>(state: &'a Value, node: &'a Value) -> &'a Value {
    match node["__ref"].as_str() {
        Some(key) => &state[key],
        None => node,
    }
}

fn rows(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn scaled(state: &Value, node: &Value, width: u64, height: u64) -> Option<Url> {
    let template = resolve(state, node)["url"].as_str()?;
    let url = template
        .replace("{width}", &width.to_string())
        .replace("{height}", &height.to_string());
    picture(&url).ok()
}

fn first_episode<'a>(state: &'a Value, work: &'a Value) -> &'a Value {
    resolve(state, &work["episodes:{}"]["edges"][0]["node"])
}

fn card(state: &Value, work: &Value) -> Option<Value> {
    let id = manga_id(work["id"].as_str()?).ok()?;
    let title = work["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let cover = scaled(state, &work["coverImage"], 480, 640).or_else(|| {
        scaled(
            state,
            &first_episode(state, work)["pages"]["thumbnailImage"],
            480,
            640,
        )
    });
    let mut row = item(
        &format!("mangano:{id}"),
        title,
        cover.as_ref().map_or("", Url::as_str),
    );
    row["url"] = json!(format!("{BASE}/works/{id}"));
    if let Some(complete) = work["isCompleted"].as_bool() {
        row["status"] = json!(if complete { "completed" } else { "ongoing" });
    }
    if let Some(author) = resolve(state, &work["user"])["displayName"]
        .as_str()
        .filter(|x| !x.is_empty())
    {
        row["authors"] = json!([author]);
    }
    Some(row)
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut listings = alloc::vec![
        listing(r, "popular", "listing.popular")?,
        listing(r, "latest", "listing.latest")?,
    ];
    for &(id, _, key) in TAGS {
        listings.push(listing(r, id, key)?);
    }
    Ok(json!({"listings":listings}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut options = alloc::vec![json!({"value":"","label":label(r, "filter.all")?})];
    for &(_, value, key) in TAGS {
        options.push(json!({"value":value,"label":label(r,key)?}));
    }
    Ok(
        json!({"filters":[{"type":"select","id":"category","scope":"search","default":"",
        "name":label(r,"filter.category")?,"options":options}],"useSearchForFilters":false}),
    )
}

fn homepage_rows(state: &Value, latest: bool) -> Vec<&Value> {
    let root = &state["ROOT_QUERY"];
    let mut featured = Vec::new();
    let latest_episodes = rows(&root["hotNewEpisodes"])
        .map(|episode| resolve(state, &resolve(state, episode)["work"]));
    let new_works = rows(&root["newWorks2"]["edges"]).map(|edge| resolve(state, &edge["node"]));
    let hot = rows(&root["hotWorks"]).map(|work| resolve(state, work));
    let ranking = resolve(state, &root["ranking"]);
    if latest {
        featured.extend(latest_episodes);
        featured.extend(new_works);
        featured.extend(hot);
    } else {
        featured.extend(hot);
        for period in ["weekly2", "monthly2", "daily2", "total2"] {
            featured
                .extend(rows(&ranking[period]["edges"]).map(|edge| resolve(state, &edge["node"])));
        }
        featured.extend(latest_episodes);
        featured.extend(new_works);
    }
    featured
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let tag = if search {
        match &args["filters"]["category"] {
            Value::Null => "",
            Value::String(tag) if tag.is_empty() => "",
            Value::String(tag) => TAGS
                .iter()
                .find(|(_, value, _)| *value == tag.as_str())
                .map(|(_, value, _)| *value)
                .ok_or("invalid_request")?,
            _ => return Err("invalid_request"),
        }
    } else {
        match &args["listingId"] {
            Value::Null => "",
            Value::String(id) if matches!(id.as_str(), "popular" | "latest") => "",
            Value::String(id) => TAGS
                .iter()
                .find(|(key, _, _)| *key == id.as_str())
                .map(|(_, value, _)| *value)
                .ok_or("invalid_request")?,
            _ => return Err("invalid_request"),
        }
    };
    let q = if search {
        args["query"].as_str().unwrap_or("").trim().to_lowercase()
    } else {
        String::new()
    };
    if q.len() > 256 {
        return Err("invalid_request");
    }

    let mut url = Url::parse(BASE).map_err(|_| "internal_error")?;
    if !tag.is_empty() {
        url.path_segments_mut()
            .map_err(|_| "internal_error")?
            .clear()
            .push("tags")
            .push(tag);
    }
    let cache = state(url.as_str())?;
    let works = if tag.is_empty() {
        homepage_rows(&cache, !search && args["listingId"] == "latest")
    } else {
        let key = format!("tag({{\"title\":\"{tag}\"}})");
        let tag = resolve(&cache, &cache["ROOT_QUERY"][key]);
        rows(&tag["works"]["edges"])
            .map(|edge| resolve(&cache, &edge["node"]))
            .collect()
    };
    let mut seen = BTreeSet::new();
    let items: Vec<_> = works
        .into_iter()
        .filter_map(|work| {
            let id = work["id"].as_str()?;
            let title = work["title"].as_str()?;
            let author = resolve(&cache, &work["user"])["displayName"]
                .as_str()
                .unwrap_or("");
            if !title.to_lowercase().contains(&q) && !author.to_lowercase().contains(&q) {
                return None;
            }
            let first = first_episode(&cache, work);
            if first["status"].as_str().is_some_and(|s| s != "PUBLIC")
                || !first["salesInfo"].is_null()
            {
                return None;
            }
            if !seen.insert(id) {
                return None;
            }
            card(&cache, work)
        })
        .collect();
    let start = (page - 1) * PAGE_SIZE;
    let next = (items.len() > start + PAGE_SIZE).then_some(page + 1);
    Ok(list_out(
        items.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn work_state(id: &str) -> Result<(String, Value)> {
    let id = manga_id(id.strip_prefix("mangano:").ok_or("invalid_request")?)?;
    Ok((format!("Work:{id}"), state(&format!("{BASE}/works/{id}"))?))
}

fn details(v: &Value) -> Result<Value> {
    let (key, cache) = work_state(args_id(v, "mangaId")?)?;
    let work = &cache[key];
    let mut row = card(&cache, work).ok_or("not_found")?;
    if let Some(description) = work["description"].as_str() {
        row["description"] = json!(description.trim());
    }
    let tags: Vec<_> = rows(&work["tags"])
        .filter_map(|tag| resolve(&cache, tag)["title"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    row["tags"] = json!(tags);
    Ok(row)
}

fn free(episode: &Value) -> bool {
    episode["status"] == "PUBLIC"
        && episode["salesInfo"].is_null()
        && episode["canViewerSkipFanwall"] == true
        && episode["canViewerSkipPaywall"] == true
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let (key, cache) = work_state(args_id(v, "mangaId")?)?;
    let work = &cache[key];
    if work.is_null() {
        return Err("not_found");
    }
    let mut seen = BTreeSet::new();
    let result = rows(&work["episodes:{}"]["edges"])
        .map(|edge| resolve(&cache, &edge["node"]))
        .enumerate()
        .filter_map(|(order, episode)| {
            if !free(episode) {
                return None;
            }
            let id = manga_id(episode["id"].as_str()?).ok()?;
            if !seen.insert(id) {
                return None;
            }
            let title = episode["title"]
                .as_str()
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map_or_else(|| format!("#{}", order + 1), String::from);
            Some(C {
                id: format!("mangano-ep:{id}"),
                title,
                url: format!("{BASE}/episodes/{id}"),
                order,
                count: episode["pages"]["totalCount"]
                    .as_u64()
                    .and_then(|x| usize::try_from(x).ok()),
            })
        })
        .collect();
    Ok(result)
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = manga_id(
        chapter
            .strip_prefix("mangano-ep:")
            .ok_or("invalid_request")?,
    )?;
    let cache = state(&format!("{BASE}/episodes/{id}"))?;
    let episode = &cache[format!("Episode:{id}")];
    if episode.is_null() {
        return Err("not_found");
    }
    if !free(episode) {
        return Err("chapter_locked");
    }
    let collection = &episode["pages"];
    let total = collection["totalCount"].as_u64().ok_or("parse_error")?;
    if collection["viewableCount"].as_u64() != Some(total) {
        return Err("chapter_locked");
    }
    let mut pages = Vec::new();
    for edge in rows(&collection["edges"]) {
        let page = resolve(&cache, &edge["node"]);
        let width = page["width"]
            .as_u64()
            .filter(|x| (1..=8192).contains(x))
            .ok_or("parse_error")?;
        let height = page["height"]
            .as_u64()
            .filter(|x| (1..=8192).contains(x))
            .ok_or("parse_error")?;
        let url = scaled(&cache, &page["image"], width, height).ok_or("parse_error")?;
        let key = page["id"].as_str().ok_or("parse_error")?;
        pages.push(page_value(chapter, key, pages.len(), url.as_str()));
    }
    if pages.len() as u64 != total {
        return Err("chapter_unavailable");
    }
    Ok(pages)
}

fn image_request(v: &Value) -> Result<Value> {
    let url = picture(args_id(v, "url")?)?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
