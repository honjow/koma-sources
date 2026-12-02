const DAYS: [&str; 7] = [
    "SUNDAY",
    "MONDAY",
    "TUESDAY",
    "WEDNESDAY",
    "THURSDAY",
    "FRIDAY",
    "SATURDAY",
];
fn valid_id(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 160
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("invalid_request");
    }
    Ok(s)
}
fn graph(op: &str, vars: Value) -> Result<Value> {
    let hash = match op {
        "home" => "b65659a4a5689bac97168591122219b69ee089d840b0415ace241d0caebee900",
        "magazineDetail" => "9a1460a42f8d04c70b23bb9ad763d0dbef2eb6f5d05dafca98ca2be8a2bfe867",
        "storyInfoList" => "acd460c52a231029d09e1ccca0aa06b99ae8163d5edff661cd64984ebb6dc4c3",
        "magazineStoryForReader" => {
            "44e35d8af09515a315b06090723b72753828cf799466e3e1d722786844676617"
        }
        "magazinesByKeywordSearch" => {
            "55c7ca6cce30d8abdb0b32d00ad678ba37c03dd9b4851daf5ab5df5d41ce3ccc"
        }
        "finishedMagazines" => "ade49c46df5ef36f15485df70f656fb14f3261e90863fcd9ffbcc10baf30bc4c",
        "serialMagazinesByDayOfWeek" => {
            "f1778757c51a4f8b59d91032096dd11b2071cb4191ca1904744672c814d16a97"
        }
        _ => return Err("invalid_request"),
    };
    let body = json!({"operationName":op,"variables":vars,"extensions":{"persistedQuery":{"version":1,"sha256Hash":hash}}});
    let raw = port_support::request(
        &format!("{BASE}/api/graphql"),
        "POST",
        json!({"Content-Type":"application/json","Accept":"application/json","X-From":"https://ganma.jp/web","Referer":"https://ganma.jp/web"}),
        Some(&body.to_string()),
    )?;
    let v: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
    if v["errors"].is_array() {
        return Err("parse_error");
    }
    if !v["data"].is_object() {
        return Err("parse_error");
    }
    Ok(v["data"].clone())
}
fn weekday() -> Result<&'static str> {
    let mut buf = [0u8; 1024];
    let n = host::http_request(
        br#"{"type":"private_session","version":1,"op":"clock"}"#,
        &mut buf,
    )
    .map_err(|_| "host_feature_required")?;
    let v: Value = serde_json::from_slice(&buf[..n]).map_err(|_| "parse_error")?;
    if v["ok"] != true {
        return Err("host_feature_required");
    };
    let s = v["gts"].as_str().ok_or("parse_error")?;
    let a = s
        .split('+')
        .next()
        .ok_or("parse_error")?
        .split('-')
        .map(str::parse::<usize>)
        .collect::<core::result::Result<Vec<_>, _>>()
        .map_err(|_| "parse_error")?;
    if a.len() != 3 || a[0] < 1 || !(1..=12).contains(&a[1]) || !(1..=31).contains(&a[2]) {
        return Err("parse_error");
    }
    let y = a[0] - usize::from(a[1] < 3);
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    Ok(DAYS[(y + y / 4 - y / 100 + y / 400 + t[a[1] - 1] + a[2]) % 7])
}
fn api_cursor(v: &Value) -> Result<Option<&str>> {
    match &v["args"]["page"]["cursor"] {
        Value::Null => Ok(None),
        x => x
            .as_str()
            .filter(|s| {
                !s.is_empty()
                    && s.len() < 512
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"+/=_-".contains(&b))
            })
            .map(Some)
            .ok_or("invalid_request"),
    }
}
fn cover(v: &Value) -> Result<&str> {
    v["todaysJacketImageURL"]
        .as_str()
        .or(v["rectangleWithLogoImageURL"].as_str())
        .or(v["squareWithLogoImageURL"].as_str())
        .ok_or("parse_error")
}
fn as_item(v: &Value) -> Result<Value> {
    let mid = valid_id(v["alias"].as_str().ok_or("parse_error")?)?;
    let mut x = item(
        mid,
        v["title"].as_str().ok_or("parse_error")?,
        &image_request(cover(v)?)?,
    );
    x["url"] = json!(format!("{BASE}/web/magazine/{mid}"));
    Ok(x)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let a = &v["args"];
    let q = if search {
        a["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let cat = if search {
        port_support::filter(
            a,
            "catalog",
            &[
                ("", ""),
                ("ranking", ""),
                ("finished", ""),
                ("MONDAY", ""),
                ("TUESDAY", ""),
                ("WEDNESDAY", ""),
                ("THURSDAY", ""),
                ("FRIDAY", ""),
                ("SATURDAY", ""),
                ("SUNDAY", ""),
            ],
        )?
    } else {
        match &a["listingId"] {
            Value::Null => "ranking",
            Value::String(id) => match id.as_str() {
                "latest" => "today",
                "popular" => "ranking",
                "finished" => "finished",
                day if DAYS.contains(&day) => day,
                _ => return Err("invalid_request"),
            },
            _ => return Err("invalid_request"),
        }
    };
    if cat == "ranking" {
        let p = pg(v)?;
        let d = graph("home", json!({}))?;
        let all = d["ranking"]["totalRanking"]
            .as_array()
            .ok_or("parse_error")?;
        let q = q.to_lowercase();
        let mut seen = BTreeSet::new();
        let xs = all
            .iter()
            .filter(|x| {
                x["title"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&q)
            })
            .map(as_item)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|x| seen.insert(x["id"].clone().to_string()))
            .collect::<Vec<_>>();
        let start = (p - 1).checked_mul(10).ok_or("invalid_request")?;
        let more = start.saturating_add(10) < xs.len();
        return Ok(list_out(
            xs.into_iter().skip(start).take(10).collect(),
            more.then_some(p + 1),
        ));
    }
    let day = if cat == "today" { weekday()? } else { cat };
    let mut cursor = api_cursor(v)?.map(String::from);
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    let mut next = None;
    // Search intersects the selected real catalogue. Continue through empty
    // result windows, but preserve the actual cursor if the bounded read ends.
    for _ in 0..8 {
        let d = if cat == "finished" {
            graph("finishedMagazines", json!({"after":cursor}))?
        } else if DAYS.contains(&day) {
            graph(
                "serialMagazinesByDayOfWeek",
                json!({"dayOfWeek":day,"after":cursor}),
            )?
        } else {
            graph(
                "magazinesByKeywordSearch",
                json!({"keyword":q,"after":cursor}),
            )?
        };
        let c = if cat == "finished" {
            &d["magazinesByCategory"]["magazines"]
        } else if DAYS.contains(&day) {
            &d["serialPerDayOfWeek"]["panels"]
        } else {
            &d["searchComic"]
        };
        for row in c["edges"].as_array().ok_or("parse_error")? {
            let row = if DAYS.contains(&day) {
                &row["node"]["storyInfo"]["magazine"]
            } else {
                &row["node"]
            };
            let x = as_item(row)?;
            if (q.is_empty()
                || x["title"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&q.to_lowercase()))
                && seen.insert(x["id"].clone().to_string())
            {
                items.push(x)
            }
        }
        next = if c["pageInfo"]["hasNextPage"] == true {
            Some(
                c["pageInfo"]["endCursor"]
                    .as_str()
                    .ok_or("parse_error")?
                    .to_string(),
            )
        } else {
            None
        };
        if next.is_none() || !items.is_empty() || q.is_empty() {
            break;
        };
        if next == cursor {
            return Err("parse_error");
        };
        cursor = next.clone();
    }
    Ok(json!({"items":items,"page":{"hasMore":next.is_some(),"nextCursor":next}}))
}
fn details(v: &Value, _r: &[u8]) -> Result<Value> {
    let mid = valid_id(args_id(v, "mangaId")?)?;
    let d = graph("magazineDetail", json!({"magazineIdOrAlias":mid}))?;
    let m = &d["magazine"];
    let mut x = item(
        mid,
        m["title"].as_str().ok_or("not_found")?,
        &image_request(cover(m)?)?,
    );
    x["description"] = json!(m["description"].as_str().unwrap_or(""));
    x["authors"] = json!(m["authorName"]
        .as_str()
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>());
    x["tags"] = json!(m["magazineTags"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|x| x["name"].as_str())
        .collect::<Vec<_>>());
    x["status"] = json!(match m["isFinished"].as_bool() {
        Some(true) => "completed",
        Some(false) => "ongoing",
        None => "unknown",
    });
    x["url"] = json!(format!("{BASE}/web/magazine/{mid}"));
    Ok(x)
}
fn locked(v: &Value) -> bool {
    v["isPurchased"] == false
        && (v["contentsAccessCondition"]["__typename"].as_str()
            != Some("FreeStoryContentsAccessCondition")
            || v["contentsAccessCondition"]["info"]["coins"]
                .as_i64()
                .is_some_and(|n| n != 0))
}
fn chapters(v: &Value, r: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mid = valid_id(args_id(v, "mangaId")?)?;
    let d = graph(
        "storyInfoList",
        json!({"magazineIdOrAlias":mid,"first":9999,"after":null}),
    )?;
    let a = d["magazine"]["storyInfos"]["edges"]
        .as_array()
        .ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    // Production Koma supplies settings in the operation request; its WAMR
    // host has no settings getter. An absent preference keeps the default.
    let hide = v["settings"]["hide_locked_ganma"].as_bool() == Some(true);
    for (i, e) in a.iter().enumerate().rev() {
        let e = &e["node"];
        let id = valid_id(e["storyId"].as_str().ok_or("parse_error")?)?;
        if !seen.insert(id.to_string()) || hide && locked(e) {
            continue;
        }
        let mut title = e["title"].as_str().unwrap_or("").to_string();
        if let Some(s) = e["subtitle"].as_str().filter(|s| !s.is_empty()) {
            title.push(' ');
            title.push_str(s)
        }
        if locked(e) {
            title = format!("{} {title}", label(r, "chapter.locked")?)
        };
        out.push(C {
            id: format!("{mid}/{id}"),
            title,
            url: format!("{BASE}/web/reader/{mid}/{id}/0"),
            count: None,
            order: i,
        })
    }
    Ok((out, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let (mid, cid) = args_id(v, "chapterId")?
        .split_once('/')
        .ok_or("invalid_request")?;
    valid_id(mid)?;
    valid_id(cid)?;
    if v["args"]["mangaId"].as_str().is_some_and(|x| x != mid) {
        return Err("invalid_request");
    };
    let d = graph(
        "magazineStoryForReader",
        json!({"magazineIdOrAlias":mid,"storyId":cid}),
    )?;
    let c = &d["magazine"]["storyContents"];
    if c["error"].as_str().is_some() || !c["pageImages"].is_object() {
        return Err("chapter_locked");
    };
    let a = &c["pageImages"];
    let n = a["pageCount"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= 3000)
        .ok_or("parse_error")?;
    let base = a["pageImageBaseURL"].as_str().ok_or("parse_error")?;
    let sign = a["pageImageSign"].as_str().ok_or("parse_error")?;
    let mut out = Vec::new();
    for i in 1..=n {
        out.push(image_request(&format!("{base}{i}.jpg?{sign}&w=4999"))?)
    }
    if let Some(s) = c["afterword"]["imageURL"]
        .as_str()
        .filter(|s| !s.is_empty())
    {
        out.push(image_request(s)?)
    };
    Ok(out)
}
fn image_request(s: &str) -> Result<String> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || u.host_str() != Some("d1bzi54d5ruxfk.cloudfront.net")
        || u.path().to_ascii_lowercase().ends_with(".avif")
    {
        return Err("invalid_request");
    };
    Ok(u.into())
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut options = vec![
        ("", label(r, "filter.all")?),
        ("ranking", label(r, "filter.ranking")?),
        ("finished", label(r, "filter.finished")?),
    ];
    for d in &DAYS {
        options.push((d, label(r, &format!("filter.{d}"))?))
    }
    let options = options
        .into_iter()
        .map(|(value, label)| json!({"value":value,"label":label}))
        .collect::<Vec<_>>();
    Ok(
        json!({"useSearchForFilters":false,"filters":[{"id":"catalog","type":"select","name":label(r,"filter.catalog")?,"scope":"search","default":"","options":options}]}),
    )
}
fn settings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"settings":[{"id":"hide_locked_ganma","kind":"boolean","name":label(r,"setting.hide_locked")?,"default":false}]}),
    )
}
