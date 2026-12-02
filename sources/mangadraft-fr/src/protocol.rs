const LISTINGS: &[&str] = &["popular", "news"];
const SITE: &[&str] = &["www.mangadraft.com"];
const IMAGE_HOSTS: &[&str] = &["www.mangadraft.com", "img.mangadraft.com"];

fn work_path(path: &str) -> Result<(&str, &str)> {
    let (kind, name) = path
        .trim_start_matches('/')
        .split_once('/')
        .ok_or("invalid_request")?;
    if !matches!(kind, "manga" | "bd" | "webtoon" | "comics") {
        return Err("invalid_request");
    }
    Ok((kind, slug(name)?))
}

fn work_id(id: &str) -> Result<(&str, &str)> {
    work_path(id.strip_prefix("md:").ok_or("invalid_request")?)
}

fn object(body: &str, key: &str) -> Result<Value> {
    let (_, suffix) = body.split_once(key).ok_or("parse_error")?;
    serde_json::Deserializer::from_str(suffix.trim_start())
        .into_iter::<Value>()
        .next()
        .ok_or("parse_error")?
        .map_err(|_| "parse_error")
}

fn api(url: &str) -> Result<Value> {
    serde_json::from_str(&get(url, true)?).map_err(|_| "parse_error")
}

fn permitted(project: &Value) -> bool {
    project["language"].as_u64() == Some(3)
        && project["min_age"].as_u64() == Some(0)
        && project["geo_available"].as_bool() == Some(true)
        && project["catalog_type"] == "comics"
        && project["visible"].as_u64() == Some(1)
        && project["validated"].as_u64() == Some(1)
}

fn checked_project(project: Value, kind: &str, name: &str) -> Result<Value> {
    let url = https(project["url"].as_str().ok_or("parse_error")?, SITE)?;
    if !permitted(&project) || project["slug"] != name || work_path(url.path())? != (kind, name) {
        return Err("permission_denied");
    }
    Ok(project)
}

fn project(kind: &str, name: &str) -> Result<Value> {
    let body = get(&format!("{BASE}/{kind}/{name}"), false)?;
    checked_project(object(&body, "window.project =")?, kind, name)
}

fn item(kind: &str, name: &str, p: &Value) -> Result<Value> {
    let title = p["name"].as_str().ok_or("parse_error")?;
    let avatar = p["avatar"]
        .as_str()
        .and_then(|s| https(s, IMAGE_HOSTS).ok())
        .filter(|u| image_kind(u) == Some(false));
    let mut item = card(
        &format!("md:{kind}/{name}"),
        title,
        avatar.as_ref().map(Url::as_str),
    );
    item["links"] = json!([{"kind":"source","url":format!("{BASE}/{kind}/{name}")}]);
    Ok(item)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = cursor(v)?;
    let mut url = if search {
        let q = query(v)?;
        if q.is_empty() || page != 1 {
            return Ok(port_support::items(vec![], None));
        }
        let mut url = https("/api/search/autocomplete", SITE)?;
        url.query_pairs_mut().append_pair("value", q);
        url
    } else {
        let order = arg(v, "listingId")?;
        if !LISTINGS.contains(&order) {
            return Err("invalid_request");
        }
        let mut url = https("/api/catalog/projects", SITE)?;
        url.query_pairs_mut().extend_pairs([
            ("order", order),
            ("type", "all"),
            ("language", "fr"),
            ("page", &page.to_string()),
            ("number", "20"),
        ]);
        url
    };
    url.set_fragment(None);
    let data = api(url.as_str())?;
    let mut items = vec![];
    let mut seen = BTreeSet::new();
    for candidate in data["data"].as_array().ok_or("parse_error")? {
        // Autocomplete also lists accounts. Age and geography must come from
        // the exact project, since catalog and autocomplete omit geography.
        if candidate["language"].as_u64() != Some(3)
            || (!search && candidate["min_age"].as_u64() != Some(0))
        {
            continue;
        }
        let Some(url) = candidate["url"].as_str().and_then(|s| https(s, SITE).ok()) else {
            continue;
        };
        let Ok((kind, name)) = work_path(url.path()) else {
            continue;
        };
        if !seen.insert((kind.to_string(), name.to_string())) {
            continue;
        }
        match project(kind, name) {
            Ok(p) if p["id"].as_u64().is_some() && p["id"] == candidate["id"] => {
                items.push(item(kind, name, &p)?)
            }
            Ok(_)
            | Err(
                "permission_denied" | "not_found" | "parse_error" | "forbidden" | "auth_required"
                | "http_error",
            ) => {}
            Err(code) => return Err(code),
        }
    }
    let next = (!search && data["links"]["next"].as_str().is_some()).then_some(page + 1);
    Ok(port_support::items(items, next))
}

fn details(v: &Value) -> Result<Value> {
    let (kind, name) = work_id(arg(v, "mangaId")?)?;
    let p = project(kind, name)?;
    let mut item = item(kind, name, &p)?;
    let summary = p["description"].as_str().unwrap_or("").trim();
    let access = p["publication_mode_label"].as_str().unwrap_or("").trim();
    item["description"] = json!(if access.is_empty() {
        summary.to_string()
    } else {
        format!("{summary}\n\n{access} · seuls les épisodes accessibles gratuitement sont inclus.")
    });
    if let Some(author) = p["user"]["name"].as_str() {
        item["authors"] = json!([author]);
    }
    if let Some(genres) = p["genres"].as_array() {
        item["tags"] = json!(genres
            .iter()
            .filter_map(|g| g["name"].as_str())
            .collect::<Vec<_>>());
    }
    item["status"] = json!(match p["project_status_id"].as_u64() {
        Some(0) => "ongoing",
        Some(1) => "completed",
        Some(2) => "hiatus",
        _ => "unknown",
    });
    Ok(item)
}

fn free_episode(e: &Value, project_id: u64) -> bool {
    e["project_id"].as_u64() == Some(project_id)
        && e["is_free"].as_bool() == Some(true)
        && e["price"].as_u64() == Some(0)
        // The site also prices chapters in credits. The other fields can all
        // indicate free even when every page is marked paying.
        && e["price_credit"].as_u64() == Some(0)
        && e["patreon_only"].as_bool() == Some(false)
        && e["is_private"].as_u64() == Some(0)
        && e["published"].as_u64() == Some(1)
        && e["nb_pages"].as_u64().is_some_and(|n| n > 0)
}

fn categories(project_id: u64) -> Result<Value> {
    api(&format!(
        "{BASE}/api/project/{project_id}/categories?grouped=true"
    ))
}

fn collect_categories<'a>(node: &'a Value, into: &mut Vec<&'a Value>) {
    if node["id"].as_u64().is_some() {
        into.push(node);
    } else if let Some(list) = node.as_array() {
        for child in list {
            collect_categories(child, into);
        }
    } else if let Some(groups) = node.as_object() {
        for child in groups.values() {
            collect_categories(child, into);
        }
    }
}

fn leaf_categories(data: &Value) -> Vec<&Value> {
    let mut all = vec![];
    for key in ["ROOT", "TOME", "CHAPTER", "SPECIAL"] {
        collect_categories(&data[key], &mut all);
    }
    let parents: BTreeSet<_> = all.iter().filter_map(|e| e["parent_id"].as_u64()).collect();
    let mut orders = BTreeMap::new();
    for e in &all {
        if let (Some(id), Some(order)) = (e["id"].as_u64(), e["order"].as_u64()) {
            orders.insert(id, order);
        }
    }
    all.retain(|e| e["id"].as_u64().is_some_and(|id| !parents.contains(&id)));
    all.sort_by_key(|e| {
        (
            e["parent_id"]
                .as_u64()
                .and_then(|id| orders.get(&id).copied())
                .unwrap_or(0),
            e["order"].as_u64().unwrap_or(u64::MAX),
            e["id"].as_u64().unwrap_or(u64::MAX),
        )
    });
    all.dedup_by_key(|e| e["id"].as_u64());
    all
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let (kind, name) = work_id(id)?;
    let p = project(kind, name)?;
    let project_id = p["id"].as_u64().ok_or("parse_error")?;
    let data = categories(project_id)?;
    Ok(leaf_categories(&data)
        .into_iter()
        .filter(|e| free_episode(e, project_id))
        .filter_map(|e| {
            let chapter = e["id"].as_u64()?;
            Some(Episode {
                id: format!("md-ch:{kind}/{name}:{chapter}"),
                title: e["name"].as_str()?.to_string(),
                url: format!("{BASE}/reader/{name}/c.{chapter}"),
                pages: e["nb_pages"].as_u64().and_then(|n| usize::try_from(n).ok()),
                number: None,
                published: e["published_at"].as_str().map(str::to_string),
            })
        })
        .collect())
}

fn free_page(p: &Value, chapter: u64) -> bool {
    p["cat"].as_u64() == Some(chapter)
        && p["paying"].as_u64() == Some(0)
        && p["delayed"].as_bool() == Some(false)
        && p["type"] == "img"
}

fn pages(v: &Value) -> Result<Value> {
    let id = arg(v, "chapterId")?;
    let (work, chapter) = id
        .strip_prefix("md-ch:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let (kind, name) = work_path(work)?;
    let chapter = number(chapter)?;
    let p = project(kind, name)?;
    let project_id = p["id"].as_u64().ok_or("parse_error")?;
    let data = categories(project_id)?;
    if !leaf_categories(&data)
        .iter()
        .any(|e| e["id"].as_u64() == Some(chapter) && free_episode(e, project_id))
    {
        return Err("chapter_locked");
    }
    let reader = get(&format!("{BASE}/reader/{name}/c.{chapter}"), false)?;
    let reader_project = checked_project(object(&reader, "window.project =")?, kind, name)?;
    let first = object(&reader, "window.firstPage =")?;
    if reader_project["id"].as_u64() != Some(project_id) || !free_page(&first, chapter) {
        return Err("chapter_locked");
    }
    let first_id = first["id"].as_u64().ok_or("parse_error")?;
    let table = api(&format!(
        "{BASE}/api/reader/listPages?first_page={first_id}&grouped_by_category=true"
    ))?;
    let group = table[chapter.to_string()]
        .as_array()
        .ok_or("chapter_unavailable")?;
    if !group
        .iter()
        .any(|p| p["id"].as_u64() == Some(first_id) && free_page(p, chapter))
    {
        return Err("chapter_locked");
    }
    let mut ordered: Vec<_> = group.iter().filter(|p| free_page(p, chapter)).collect();
    ordered.sort_by_key(|p| p["number"].as_u64().unwrap_or(u64::MAX));
    let mut seen = BTreeSet::new();
    let mut pages = vec![];
    for p in ordered {
        let key = p["id"].as_u64().ok_or("parse_error")?;
        if !seen.insert(key) {
            continue;
        }
        let mut url = https(p["url"].as_str().ok_or("parse_error")?, IMAGE_HOSTS)?;
        if image_kind(&url) != Some(true) {
            return Err("parse_error");
        }
        url.set_query(Some("size=full"));
        pages.push(json!({"id":format!("{id}:{key}"), "index":pages.len(), "image":{"kind":"url","url":url.as_str()}}));
    }
    Ok(json!({"chapterId":id,"pages":pages}))
}

fn image_kind(u: &Url) -> Option<bool> {
    if u.fragment().is_some() {
        return None;
    }
    match u.host_str()? {
        "www.mangadraft.com" if u.path().starts_with("/image/avatar/") && u.query().is_none() => {
            Some(false)
        }
        "img.mangadraft.com" if u.path().starts_with("/avatar/") && u.query().is_none() => {
            Some(false)
        }
        "www.mangadraft.com"
            if u.path().strip_prefix("/image/page/").is_some_and(|key| {
                !key.is_empty() && key.bytes().all(|b| b.is_ascii_hexdigit())
            }) && matches!(u.query(), None | Some("size=full")) =>
        {
            Some(true)
        }
        _ => None,
    }
}

fn resolve(v: &Value, _: &[u8]) -> Result<Value> {
    let url = https(arg(v, "url")?, IMAGE_HOSTS)?;
    let page = arg(v, "pageId")?;
    match image_kind(&url) {
        Some(true) if page.starts_with("md-ch:") => {}
        Some(false) if work_id(page).is_ok() => {}
        _ => return Err("invalid_request"),
    }
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
