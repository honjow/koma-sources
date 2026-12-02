const WORK: &str = "comocosplay:work:";
const CHAPTER: &str = "comocosplay:gallery:";
const SITENO: &str = "1042250";
// Native archive tags with published photos. Keep the site's IDs and titles so
// a listing, a keyword filter, and the original category URL select the same works.
const TAGS: &[(&str, &str, Option<&str>)] = &[
    ("7468711", "SAO", Some("tag.sao")),
    ("3352331", "ドールズフロントライン", Some("tag.gfl")),
    ("3351851", "FGO", Some("tag.fgo")),
    ("3420351", "リトルアーモリー", Some("tag.little_armory")),
    ("3352796", "ストリートファイターシリーズ", None),
    ("3351878", "BLACK LAGOON", None),
    ("3399643", "セーラームーンシリーズ", None),
    ("3362704", "ヴァンパイア シリーズ", None),
    ("3401623", "プリズマ⭐︎イリヤ", None),
    ("3422009", "艦これ", None),
    ("7468924", "そのほか", None),
    ("3795654", "天元突破グレンラガン", None),
    ("7468638", "フェアリーテイル", None),
    ("3355729", "魔法少女まどか⭐︎マギカ", None),
    ("3729909", "エルフ村", None),
    ("3423416", "クイーンズブレイドシリーズ", None),
    ("3417972", "ギルディギア", None),
    ("3354451", "ディズニー", None),
    ("7493412", "隣の席の子の秘密", None),
    ("7469047", "幽々白書", None),
    ("7469006", "僕の心のヤバい奴", None),
    ("7468908", "プロジェクト東京ドールズ", None),
    ("7468790", "ふしぎ遊戯", None),
    ("7468789", "ヒロアカ", None),
    ("7468644", "けいおん！", None),
    ("7468447", "サムスピ", None),
    ("3795641", "ニトロスーパーソニック", None),
    ("3710498", "魔法騎士レイアース", None),
    ("3429966", "とっても！ラッキーマン", None),
    ("3429861", "赤ずきんチャチャ", None),
    ("3420352", "パンティ&ストッキングwithガーターベルト", None),
    ("3416877", "可憐戦隊ラ・バニーズ", None),
    ("3407122", "一騎当千", None),
    ("3399614", "kof", None),
    ("3360324", "青の祓魔師", None),
    ("3360323", "スレイヤーズ", None),
    ("3355889", "ローゼンメイデン", None),
    ("3355698", "FEH", None),
    ("3354425", "仮面ライダーシリーズ", None),
    ("3352658", "創作", None),
    ("3352091", "サバゲっぱなし", None),
];

fn tag_name(r: &[u8], name: &str, key: Option<&str>) -> Result<String> {
    match key {
        Some(key) => label(r, key),
        None => Ok(name.to_string()),
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    let mut rows = vec![listing(r, "archive", "listing.gallery")?];
    for &(id, name, key) in TAGS {
        rows.push(json!({
            "id": id, "name": tag_name(r, name, key)?,
            "supportsPaging": true, "supportsFilters": false
        }));
    }
    Ok(json!({"listings": rows}))
}

fn filters(r: &[u8]) -> Result<Value> {
    let mut options = vec![json!({"value": "", "label": label(r, "filter.all")?})];
    for &(value, name, key) in TAGS {
        options.push(json!({"value": value, "label": tag_name(r, name, key)?}));
    }
    Ok(search_filters(vec![
        json!({"type":"select","id":"category","name":label(r,"filter.category")?,"scope":"search","default":"","options":options}),
    ]))
}

fn state(url: &str) -> Result<Value> {
    let body = http(url)?;
    // The public site hydrates its archive and each gallery from this JSON.
    // Read the raw script so HTML text normalization cannot alter JSON strings.
    let data = body
        .split_once("<script id=\"__NEXT_DATA__\" type=\"application/json\">")
        .and_then(|(_, tail)| tail.split_once("</script>").map(|(data, _)| data))
        .ok_or("parse_error")?;
    let data: Value = serde_json::from_str(data).map_err(|_| "parse_error")?;
    let state = data["props"]["pageProps"]["state"].clone();
    if state["siteConfig"]["siteId"] != SITENO {
        return Err("parse_error");
    }
    Ok(state)
}

fn photo(raw: &str) -> Option<Url> {
    let url = image_url(raw).ok()?;
    (url.fragment().is_none()
        && url
            .path()
            .starts_with("/madrid-prd/madrid-web/images/sites/1042250/")
        && is_picture(&url))
    .then_some(url)
}

fn images(row: &Value) -> Vec<Url> {
    let mut seen = BTreeSet::new();
    row["contents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|value| value["type"] == "image")
        .filter_map(|value| photo(value["url"].as_str()?))
        .filter(|url| seen.insert(url.as_str().to_string()))
        .collect()
}

fn post_id(row: &Value) -> Option<u64> {
    if row["siteId"] != SITENO || row["status"] != "publish" {
        return None;
    }
    positive(row["id"].as_str()?)
}

fn item_from(row: &Value) -> Option<Value> {
    let id = post_id(row)?;
    let title = row["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let mut urls = images(row);
    let cover = urls.first_mut()?;
    cover.query_pairs_mut().append_pair("width", "480");
    let mut m = item(&format!("{WORK}{id}"), title, cover.as_str());
    m["url"] = json!(format!("{BASE}/posts/{id}"));
    let author = row["user"]["nickname"].as_str().unwrap_or("").trim();
    if !author.is_empty() {
        m["authors"] = json!([author]);
    }
    let tags = row["blogCategories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tag| tag["label"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    m["tags"] = json!(tags);
    m["status"] = json!("completed");
    Some(m)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let args = &v["args"];
    let category = if search {
        match args["filters"].get("category") {
            Some(value) => value.as_str().ok_or("invalid_request")?,
            None => "",
        }
    } else {
        match args["listingId"].as_str() {
            None | Some("archive") => "",
            Some(id) => id,
        }
    };
    if !category.is_empty() && !TAGS.iter().any(|&(id, _, _)| id == category) {
        return Err("invalid_request");
    }
    let query = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let (url, section, remote, second) = if query.is_empty() {
        let url = if category.is_empty() {
            format!("{BASE}/posts/page/{page}?type=grid")
        } else if page == 1 {
            format!("{BASE}/posts/categories/{category}")
        } else {
            format!("{BASE}/posts/categories/{category}/page/{page}")
        };
        (url, "postList", page, false)
    } else {
        if query.len() > 192 || matches!(query, "." | "..") || query.contains('/') {
            return Err("invalid_request");
        }
        let remote = (page - 1) / 2 + 1;
        let mut url = Url::parse(BASE).map_err(|_| "internal_error")?;
        url.path_segments_mut()
            .map_err(|_| "internal_error")?
            .extend(["search", "q", query, "page", &remote.to_string()]);
        (url.to_string(), "keywordSearch", remote, page % 2 == 0)
    };
    let response = state(&url)?;
    let Some(list) = response[section]
        .as_object()
        .and_then(|obj| obj.values().next())
    else {
        return Ok(list_out(vec![], None));
    };
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let results = list["data"].as_array().ok_or("parse_error")?;
    for hit in results {
        let row = if section == "keywordSearch" {
            &hit["blogPost"]
        } else {
            hit
        };
        let matches = category.is_empty()
            || row["blogCategories"]
                .as_array()
                .is_some_and(|tags| tags.iter().any(|tag| tag["id"] == category));
        if matches && post_id(row).is_some_and(|id| seen.insert(id)) {
            if let Some(item) = item_from(row) {
                rows.push(item);
            }
        }
    }
    let position = &list["meta"]["pagination"];
    // The service may return a first-page response on older out-of-range paths.
    if position["page"].as_u64() != Some(remote as u64) {
        return Ok(list_out(vec![], None));
    }
    let has_after = position["offset"]
        .as_u64()
        .zip(position["total"].as_u64())
        .is_some_and(|(offset, total)| offset + (results.len() as u64) < total);
    if section == "postList" {
        return Ok(list_out(rows, has_after.then_some(page + 1)));
    }
    const PER_SCREEN: usize = 10;
    if rows.len() > PER_SCREEN && !second {
        rows.truncate(PER_SCREEN);
        return Ok(list_out(rows, Some(page + 1)));
    }
    if second {
        rows = rows.into_iter().skip(PER_SCREEN).take(PER_SCREEN).collect();
    }
    let next = has_after.then_some(if second { page + 1 } else { page + 2 });
    Ok(list_out(rows, next))
}

fn load_post(id: u64) -> Result<Value> {
    let value = state(&format!("{BASE}/posts/{id}"))?;
    let data = &value["postDetail"][&format!("postDetail-blogPostId:{id}")]["data"];
    if post_id(data) != Some(id) {
        return Err("not_found");
    }
    Ok(data.clone())
}

fn manga_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn details(v: &Value) -> Result<Value> {
    let id = manga_id(v)?;
    let row = load_post(id)?;
    let mut m = item_from(&row).ok_or("not_found")?;
    let description = row["contents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|part| part["type"] == "text")
        .filter_map(|part| Node::parse(part["value"].as_str()?).ok()?.text().ok())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if !description.is_empty() {
        m["description"] = json!(description);
    }
    Ok(m)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = manga_id(v)?;
    let row = load_post(id)?;
    let count = images(&row).len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{id}"),
        url: format!("{BASE}/posts/{id}"),
        title: row["title"].as_str().ok_or("parse_error")?.to_string(),
        order: 0,
        count: Some(count),
    }])
}

fn reader(id: &str) -> Result<Vec<Value>> {
    let num = id
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    let row = load_post(num)?;
    Ok(images(&row)
        .into_iter()
        .enumerate()
        .map(|(i, url)| page_value(id, &i.to_string(), i, url.as_str()))
        .collect())
}

fn allowed_image_host(host: &str) -> bool {
    host == "cdn.amebaowndme.com"
}

fn image_request(v: &Value) -> Result<Value> {
    let url = photo(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":url.as_str(),"headers":image_headers()}))
}
