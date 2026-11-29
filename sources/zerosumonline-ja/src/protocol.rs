mod model;
use model::{normalized, project, valid_tag};
const ORDER_KEY: &str = "chapterOrder_zerosumonline";
const API: &str = "https://api.zerosumonline.com/api/v1";
fn allowed_image_host(h: &str) -> bool {
    h == "contents.zerosumonline.com"
}
fn extra_settings(_: &[u8], _: &mut Vec<Value>) -> Result<()> {
    Ok(())
}
fn api_url(path: &str, pairs: &[(&str, &str)]) -> Result<String> {
    let mut u = Url::parse(&format!("{API}/{path}")).map_err(|_| "invalid_request")?;
    for (k, v) in pairs {
        u.query_pairs_mut().append_pair(k, v);
    }
    u.query_pairs_mut().append_pair("format", "json");
    Ok(u.to_string())
}
fn listings(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"listings":[{"id":"latest","kind":"latest","name":label(r,"listing.updated")?,"supportsPaging":true,"supportsFilters":false},{"id":"catalog","name":label(r,"listing.catalog")?,"supportsPaging":true,"supportsFilters":false}]}),
    )
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut out = json!({"filters":[{"id":"sort","type":"select","name":label(r,"filter.sort")?,"scope":"search","default":"date","options":[{"value":"date","label":label(r,"sort.date")?},{"value":"title","label":label(r,"sort.title")?},{"value":"author","label":label(r,"sort.author")?}]}]});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        out["useSearchForFilters"] = json!(true)
    };
    Ok(out)
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = pg(v)?;
    let sort = if search {
        v["args"]["filters"]["sort"].as_str().unwrap_or("date")
    } else {
        match v["args"]["listingId"].as_str().unwrap_or("latest") {
            "latest" => "date",
            "catalog" => "title",
            _ => return Err("invalid_request"),
        }
    };
    if !matches!(sort, "date" | "title" | "author") {
        return Err("invalid_request");
    };
    // The public JSON route exposes the same title entities as upstream's protobuf
    // API. One bounded request covers the whole current catalogue, allowing true
    // keyword + sort intersection without an empty-page continuation loop.
    let j = jget(&api_url("list", &[("category", "series"), ("sort", sort)])?)?;
    let rows = j["titles"].as_array().ok_or("parse_error")?;
    if rows.len() > 4000 {
        return Err("result_too_large");
    };
    let query = if search {
        normalized(v["args"]["query"].as_str().unwrap_or(""))
    } else {
        String::new()
    };
    let mut seen = BTreeSet::new();
    let xs = rows
        .iter()
        .filter(|x| {
            query.is_empty()
                || normalized(x["name"].as_str().unwrap_or("")).contains(&query)
                || normalized(x["author"].as_str().unwrap_or("")).contains(&query)
        })
        .filter_map(project)
        .filter(|x| seen.insert(x["id"].as_str().unwrap_or("").to_string()))
        .collect::<Vec<_>>();
    let offset = (page - 1) * 20;
    let next = (offset + 20 < xs.len()).then_some(page + 1);
    Ok(list_out(
        xs.into_iter().skip(offset).take(20).collect(),
        next,
    ))
}
fn mid(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix("zerosum:")
        .filter(|s| valid_tag(s))
        .ok_or("invalid_request")
}
fn title_data(tag: &str) -> Result<Value> {
    let j = jget(&api_url("title", &[("tag", tag)])?)?;
    if j["title"]["tag"] != tag {
        return Err("not_found");
    };
    Ok(j)
}
fn details(v: &Value) -> Result<Value> {
    project(&title_data(mid(v)?)?["title"]).ok_or("parse_error")
}
fn chapter_rows(j: &Value) -> Result<Vec<&Value>> {
    let mut rows = j["chapters"]
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter(|x| x["id"].as_u64().is_some())
        .collect::<Vec<_>>();
    rows.sort_by_key(|x| {
        (
            x["startTime"].as_u64().unwrap_or(0),
            x["id"].as_u64().unwrap_or(0),
        )
    });
    Ok(rows)
}
fn chapters(v: &Value) -> Result<(Vec<C>, Option<usize>)> {
    let tag = mid(v)?;
    let j = title_data(tag)?;
    let mut seen = BTreeSet::new();
    let cs = chapter_rows(&j)?
        .into_iter()
        .filter(|x| seen.insert(x["id"].as_u64().unwrap_or(0)))
        .enumerate()
        .map(|(i, x)| {
            let id = x["id"].as_u64().unwrap_or(0);
            C {
                id: format!("zerosum-ch:{tag}/{id}"),
                title: x["name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .unwrap_or_else(|| format!("#{id}")),
                url: format!("{BASE}/detail/{tag}"),
                order: i,
                locked: false,
            }
        })
        .collect();
    finish_chapters(v, cs)
}
fn reader(v: &Value, _: &[u8]) -> Result<Vec<Value>> {
    let cid = args_id(v, "chapterId")?;
    let (tag, id) = cid
        .strip_prefix("zerosum-ch:")
        .and_then(|s| s.split_once('/'))
        .ok_or("invalid_request")?;
    if !valid_tag(tag) || id.parse::<u64>().is_err() {
        return Err("invalid_request");
    };
    let j = title_data(tag)?;
    if !chapter_rows(&j)?
        .iter()
        .any(|x| x["id"].as_u64().map(|x| x.to_string()).as_deref() == Some(id))
    {
        return Err("chapter_locked");
    };
    let raw = http_method(&api_url("viewer", &[("chapter_id", id)])?, "POST", Some(""))?;
    let j: Value = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
    if j["titleTag"] != tag {
        return Err("chapter_locked");
    };
    let rows = j["pages"].as_array().ok_or("chapter_locked")?;
    let mut pages = vec![];
    for x in rows {
        let Some(raw) = x["imageUrl"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let u = image_url(raw)?;
        pages.push(page_value(cid, pages.len(), u.as_str()));
    }
    // Ending advertisements and store links are deliberately outside the page list.
    Ok(pages)
}
