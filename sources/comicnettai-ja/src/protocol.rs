mod publus_pack;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
const ORDER_KEY: &str = "chapterOrder_nettai";
fn text(n: &Node, selector: &str) -> String {
    n.one(selector)
        .and_then(|x| x.text().ok())
        .unwrap_or_default()
}
fn numeric(s: &str) -> Result<&str> {
    if !s.is_empty() && s.len() <= 12 && s.bytes().all(|c| c.is_ascii_digit()) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
fn mid(v: &Value) -> Result<&str> {
    numeric(
        args_id(v, "mangaId")?
            .strip_prefix("nettai:")
            .ok_or("invalid_request")?,
    )
}
fn official(s: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, s)?;
    if u.scheme() != "https" || u.host_str() != Some("www.comicnettai.com") {
        return Err("invalid_request");
    };
    Ok(u)
}
fn image_url(s: &str) -> Result<Url> {
    let u = port_support::absolute(BASE, s)?;
    if u.scheme() != "https"
        || !matches!(
            u.host_str(),
            Some("cdn.comicnettai.com" | "www.comicnettai.com")
        )
        || u.path().ends_with(".avif")
    {
        return Err("invalid_request");
    };
    Ok(u)
}
fn filters(r: &[u8]) -> Result<Value> {
    let mut fs = vec![
        select(
            r,
            "range",
            "filter.range",
            &[("all", "range.all"), ("recent", "range.recent")],
            "all",
        )?,
        select(
            r,
            "order",
            "filter.order",
            &[("site", "sort.site"), ("title", "sort.title")],
            "site",
        )?,
    ];
    for f in &mut fs {
        f["scope"] = json!("search");
    }
    let mut out = json!({"filters":fs});
    if koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1") {
        out["useSearchForFilters"] = json!(true);
    }
    Ok(out)
}
fn settings(r: &[u8]) -> Result<Value> {
    let mut f = select(
        r,
        ORDER_KEY,
        "setting.chapter_order",
        &[("asc", "sort.asc"), ("desc", "sort.desc")],
        "asc",
    )?;
    f["kind"] = json!("select");
    Ok(json!({"settings":[f]}))
}
fn browse(v: &Value, search: bool) -> Result<Value> {
    let p = pg(v)?;
    if p > 500 {
        return Err("invalid_request");
    };
    let f = &v["args"]["filters"];
    let range = if search {
        f["range"].as_str().unwrap_or("all")
    } else if v["args"]["listingId"] == "latest" {
        "recent"
    } else {
        "all"
    };
    if !["all", "recent"].contains(&range) {
        return Err("invalid_request");
    };
    let q = if search {
        v["args"]["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 256 {
        return Err("invalid_request");
    };
    if range == "recent" && p != 1 {
        return Ok(list_out(vec![], None));
    };
    let mut u = official(if range == "recent" {
        "/"
    } else if q.is_empty() {
        "/series"
    } else {
        "/search"
    })?;
    if range != "recent" {
        u.query_pairs_mut().append_pair("page", &p.to_string());
        if !q.is_empty() {
            u.query_pairs_mut().append_pair("q", q);
        }
    }
    let d = html(u.as_str())?;
    let selector = if range == "recent" {
        "a.comic__link"
    } else {
        "a.full--comic__item"
    };
    let mut xs = vec![];
    let mut seen = BTreeSet::new();
    for n in d.all(selector)? {
        let url = official(&n.attr("href")?)?;
        let id = url
            .path()
            .strip_prefix("/book/")
            .and_then(|x| numeric(x).ok())
            .ok_or("parse_error")?;
        let title = text(
            &n,
            if range == "recent" {
                ".comic__title"
            } else {
                ".full--comic__title"
            },
        );
        if title.is_empty() || !seen.insert(id.to_string()) {
            continue;
        };
        if range == "recent"
            && !q.is_empty()
            && !n.text()?.to_lowercase().contains(&q.to_lowercase())
        {
            continue;
        };
        let image = n.require("img")?;
        let cover = image.attr("data-src").or_else(|_| image.attr("src"))?;
        image_url(&cover)?;
        let mut m = item(&format!("nettai:{id}"), &title, &cover);
        m["url"] = json!(url.as_str());
        xs.push(m);
    }
    let order = if search {
        f["order"].as_str().unwrap_or("site")
    } else {
        "site"
    };
    match order {
        "title" => xs.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str())),
        "site" => {}
        _ => return Err("invalid_request"),
    };
    let next = if range != "recent"
        && d.one(".pagenation__item:not(.is-hidde) .pagenation__item__link--next")
            .is_some()
    {
        Some(p + 1)
    } else {
        None
    };
    Ok(list_out(xs, next))
}
fn details(v: &Value, _: &[u8]) -> Result<Value> {
    let id = mid(v)?;
    let url = format!("{BASE}/book/{id}");
    let d = html(&url)?;
    let title = text(&d, ".detail--title");
    if title.is_empty() {
        return Err("not_found");
    };
    let cover = d.require(".detail-catch__img")?.attr("src")?;
    image_url(&cover)?;
    let mut m = item(&format!("nettai:{id}"), &title, &cover);
    m["url"] = json!(url);
    m["description"] = json!(text(&d, ".detail--discription"));
    m["authors"] = json!(d
        .all(".detail__author__item")?
        .into_iter()
        .map(|n| n.text())
        .collect::<Result<Vec<_>>>()?);
    m["tags"] = json!([]);
    Ok(m)
}
struct PublicEpisode {
    id: String,
    title: String,
    url: String,
}
fn catalogue(book: &str) -> Result<Vec<PublicEpisode>> {
    let mut u = format!("{BASE}/book/{book}");
    let mut seen_urls = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut out = vec![];
    for _ in 0..64 {
        if koma_source_sdk::host::check_cancel() {
            return Err("cancelled");
        };
        if !seen_urls.insert(u.clone()) {
            return Err("parse_error");
        };
        let d = html(&u)?;
        for n in d.all("a.detail--product__item")? {
            let reader = official(&n.attr("href")?)?;
            if reader.path() != "/publus/viewer.html"
                || !reader
                    .query_pairs()
                    .any(|(k, v)| k == "cid" && !v.is_empty())
            {
                continue;
            };
            let thumb = image_url(&n.require(".detail--product__thum")?.attr("data-src")?)?;
            let product = thumb.path().split('/').nth(3).ok_or("parse_error")?;
            numeric(product)?;
            let id = format!("nettai-ch:{book}:{product}");
            if !ids.insert(id.clone()) {
                return Err("parse_error");
            };
            out.push(PublicEpisode {
                id,
                title: text(&n, ".detail--product__item__title"),
                url: reader.to_string(),
            });
        }
        if let Some(next) = d.one(".pagenation__item:not(.is-hidde) .pagenation__item__link--next")
        {
            let next = official(&next.attr("href")?)?;
            if next.path() != format!("/book/{book}") {
                return Err("parse_error");
            };
            u = next.to_string();
        } else {
            return Ok(out);
        }
    }
    Err("result_too_large")
}
fn chapters(v: &Value, _: &[u8]) -> Result<(Vec<C>, Option<usize>)> {
    let mut rows = catalogue(mid(v)?)?;
    rows.reverse();
    let mut cs = rows
        .into_iter()
        .enumerate()
        .map(|(i, e)| C {
            id: e.id,
            title: e.title,
            url: e.url,
            count: None,
            order: i,
            locked: false,
        })
        .collect::<Vec<_>>();
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "desc" => cs.reverse(),
        "asc" => {}
        _ => return Err("invalid_request"),
    };
    Ok((cs, None))
}
fn reader(v: &Value) -> Result<Vec<String>> {
    let id = args_id(v, "chapterId")?;
    let rest = id.strip_prefix("nettai-ch:").ok_or("invalid_request")?;
    let (book, product) = rest.split_once(':').ok_or("invalid_request")?;
    numeric(book)?;
    numeric(product)?;
    let episode = catalogue(book)?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("chapter_locked")?;
    let u = official(&episode.url)?;
    let cid = u
        .query_pairs()
        .find(|(k, _)| k == "cid")
        .map(|(_, v)| v.into_owned())
        .ok_or("parse_error")?;
    let mut api = official("/api/viewer/c")?;
    api.query_pairs_mut().append_pair("cid", &cid);
    let j: Value = serde_json::from_str(&http(api.as_str(), None)?).map_err(|_| "parse_error")?;
    if j["status"] != "200" && j["status"] != 200 {
        return Err("chapter_locked");
    };
    let mut base = image_url(j["url"].as_str().ok_or("chapter_locked")?)?;
    if base.host_str() != Some("cdn.comicnettai.com")
        || !base.path().contains("/epub/book_contents/")
    {
        return Err("parse_error");
    };
    base.set_path(&format!("{}/", base.path().trim_end_matches('/')));
    let config: Value = serde_json::from_str(&http(
        base.join("configuration_pack.json")
            .map_err(|_| "parse_error")?
            .as_str(),
        None,
    )?)
    .map_err(|_| "parse_error")?;
    let (config, keys) = publus_pack::unpack(config).ok_or("parse_error")?;
    let entries = config["configuration"]["contents"]
        .as_array()
        .ok_or("parse_error")?;
    if entries.len() > 1000 {
        return Err("result_too_large");
    };
    let mut urls = vec![];
    for e in entries {
        let file = e["file"].as_str().ok_or("parse_error")?;
        let p = &config[file]["FileLinkInfo"]["PageLinkInfoList"][0]["Page"];
        let no = p["No"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .filter(|n| *n >= 0)
            .ok_or("parse_error")?;
        let path = publus_pack::filename(file, no, keys.as_ref());
        let mut image = base.join(&path).map_err(|_| "parse_error")?;
        if !p["DummyWidth"].is_null() {
            let cfg = json!({"file":file,"no":no,"width":p["Size"]["Width"],"height":p["Size"]["Height"],"blockWidth":p["BlockWidth"],"blockHeight":p["BlockHeight"],"ns":p["NS"],"ps":p["PS"],"rs":p["RS"],"keys":keys});
            let bytes = serde_json::to_vec(&cfg).map_err(|_| "parse_error")?;
            image.set_fragment(Some(&format!(
                "koma-publus={}",
                URL_SAFE_NO_PAD.encode(bytes)
            )));
        }
        urls.push(image.to_string());
    }
    Ok(urls)
}
fn image_request(v: &Value, r: &[u8]) -> Result<Value> {
    let mut u = image_url(args_id(v, "url")?)?;
    let mut out = json!({"url":"","headers":{"Referer":format!("{BASE}/"),"Accept":"image/jpeg,image/png,image/webp"}});
    if let Some(f) = u.fragment() {
        let s = f.strip_prefix("koma-publus=").ok_or("invalid_request")?;
        if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
            return Err("host_feature_required");
        };
        let bytes = URL_SAFE_NO_PAD.decode(s).map_err(|_| "invalid_request")?;
        if bytes.len() > 8192 {
            return Err("invalid_request");
        };
        let cfg = core::str::from_utf8(&bytes).map_err(|_| "invalid_request")?;
        serde_json::from_str::<Value>(cfg).map_err(|_| "invalid_request")?;
        out["requiredImageDecode"] = json!({"kind":"wasm_image_v1","pixels":cfg});
    }
    u.set_fragment(None);
    out["url"] = json!(u.as_str());
    Ok(out)
}
