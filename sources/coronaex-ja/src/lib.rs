#![no_std]

extern crate alloc;
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    host,
    source::{SourceCapabilities, SourceInfo},
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::Result;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://to-corona-ex.com/";
const DESCRIPTION: &str = "TO Books adapts its novels into manga, from the otherworldly saga Ascendance of a Bookworm to the school gardening story Kusunoki Senpai no Fushigi na Engeibu. Selected chapters are open for preview, with further access set by the publisher.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.coronaex.ja.koma",
    name: "コロナEX",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "ja",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    home: false,
    filters: true,
    settings: false,
    credentials: false,
    image_request: true,
};
koma_source_sdk::koma_source_buffers! {
    payload: 512 * 1024, http_out: 4 * 1024 * 1024, body: 2 * 1024 * 1024,
    http_req: 4096, scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

koma_source_sdk::koma_source_exports!("coronaex_ja", typed_chapters, chapter_failure);

mod genres;
use alloc::collections::BTreeSet;
use base64::{engine::general_purpose::STANDARD, Engine};
use koma_source_sdk::{
    json_utils::json_object_member, localization::Catalog, runtime::Context, source_protocol,
};

const API: &str = "https://api.to-corona-ex.com";
const CDN: &str = "cdn.to-corona-ex.com";
const PUBLIC_ENVIRONMENT: &str = "K4FWy7Iqott9mrw37hDKfZ2gcLOwO-kiLHTwXT8ad1E=";

fn api(path: &str, params: &[(&str, &str)]) -> Result<Value> {
    let mut url = Url::parse(&format!("{API}{path}")).map_err(|_| "invalid_request")?;
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params);
    }
    if host::check_cancel() {
        return Err("cancelled");
    }
    let request = json!({
        "version":1, "method":"GET", "url":url.as_str(), "responseKind":"bodyText", "timeoutMs":15000,
        "headers":{"Accept":"application/json","Origin":SITE.trim_end_matches('/'),
                   "Referer":SITE,"X-Api-Environment-Key":PUBLIC_ENVIRONMENT}
    });
    let request = serde_json::to_vec(&request).map_err(|_| "internal_error")?;
    let response = http_out();
    let len = host::http_request(&request, response).map_err(|_| "network_error")?;
    let response = &response[..len];
    if path.ends_with("/begin_reading") && json_object_member(response, b"status") == Some(b"402") {
        return Err("chapter_locked");
    }
    let body = body_buf();
    let len = source_protocol::body(response, body)?;
    serde_json::from_slice(&body[..len]).map_err(|_| "parse_error")
}

fn numeric_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 20 && value.bytes().all(|b| b.is_ascii_digit())
}

fn arg_id<'a>(args: &'a Value, key: &str, prefix: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .and_then(|id| id.strip_prefix(prefix))
        .filter(|id| numeric_id(id))
        .ok_or("invalid_request")
}

fn resource_id(row: &Value) -> Result<&str> {
    row["id"]
        .as_str()
        .filter(|id| numeric_id(id))
        .ok_or("parse_error")
}

fn image_url(raw: &str) -> Option<Url> {
    let url = Url::parse(raw).ok()?;
    (url.scheme() == "https"
        && url.host_str() == Some(CDN)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

fn manga(row: &Value, details: bool) -> Result<Value> {
    let id = resource_id(row)?;
    let title = row["title"]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or("parse_error")?;
    let cover = match row["cover_image_url"].as_str().and_then(image_url) {
        Some(url) => json!({"kind":"url","url":url.as_str(),"headers":{}}),
        None => json!({"kind":"none"}),
    };
    let mut data = json!({"id":format!("comic:{id}"),"title":title,"language":"ja",
        "cover":cover,"contentRating":"safe","links":[{"kind":"source","url":format!("{SITE}comics/{id}")}]});
    if details {
        let mut description = String::from(row["description"].as_str().unwrap_or(""));
        if let Some(copyright) = row["copyright"].as_str().filter(|s| !s.trim().is_empty()) {
            if !description.is_empty() {
                description.push_str("\n\n");
            }
            description.push_str(copyright);
        }
        data["description"] = json!(description);
        if let Some(alt) = row["title_alphanumeric"]
            .as_str()
            .or_else(|| row["title_yomigana"].as_str())
        {
            if !alt.trim().is_empty() {
                data["alternateTitles"] = json!([alt]);
            }
        }
        let authors: Vec<_> = row["authors"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|author| {
                let name = author["name"].as_str()?;
                Some(match author["role"].as_str() {
                    Some(role) => format!("{role}: {name}"),
                    None => String::from(name),
                })
            })
            .collect();
        let tags: Vec<_> = row["genres"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|genre| genre["name"].as_str())
            .collect();
        data["authors"] = json!(authors);
        data["tags"] = json!(tags);
    }
    Ok(data)
}

fn resources(data: &Value) -> Result<&Vec<Value>> {
    data["resources"].as_array().ok_or("parse_error")
}

fn next_cursor(data: &Value) -> Result<Option<&str>> {
    match &data["next_cursor"] {
        Value::Null => Ok(None),
        Value::String(cursor) if !cursor.is_empty() && cursor.len() <= 512 => Ok(Some(cursor)),
        _ => Err("parse_error"),
    }
}

fn browse(args: &Value, search: bool) -> Result<Value> {
    let cursor = args["page"]["cursor"].as_str();
    let keyword = if search {
        args["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    let latest = !search
        && match args["listingId"].as_str() {
            Some("latest") => true,
            Some("title") => false,
            _ => return Err("invalid_request"),
        };
    let (path, mut params) = if !keyword.is_empty() {
        (
            "/search/comics",
            vec![("keyword", keyword), ("limit", "24")],
        )
    } else {
        let mut params = if latest {
            vec![
                ("limit", "12"),
                ("order", "desc"),
                ("sort", "latest_episode_published_at"),
            ]
        } else {
            vec![
                ("limit", "24"),
                ("order", "asc"),
                ("sort", "title_yomigana"),
            ]
        };
        // Genre belongs to the search context. The two browse tabs keep the
        // unfiltered feeds from CoronaEx.kt.
        if search {
            let genre = match args["filters"].get("genre") {
                None => "",
                Some(value) => value.as_str().ok_or("invalid_request")?,
            };
            if !genre.is_empty() {
                if !genres::GENRES.iter().any(|(id, _)| *id == genre) {
                    return Err("invalid_request");
                }
                params.push(("genre_id", genre));
            }
        }
        ("/comics", params)
    };
    if let Some(cursor) = cursor {
        params.push(("after_than", cursor));
    }
    let response = api(path, &params)?;
    let next = next_cursor(&response)?;
    if next.is_some() && next == cursor {
        return Err("parse_error");
    }
    let items = resources(&response)?
        .iter()
        .map(|row| manga(row, false))
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"items":items,"page":{"hasMore":next.is_some(),"nextCursor":next}}))
}

fn typed_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let comic = arg_id(&input["args"], "mangaId", "comic:")?;
    let manga_id = format!("comic:{comic}");
    let mut rows = Vec::new();
    let mut ids = BTreeSet::new();
    let mut cursors = BTreeSet::new();
    let mut cursor = None::<String>;
    loop {
        let mut params = vec![
            ("comic_id", comic),
            ("episode_status", "free_viewing"),
            ("limit", "100"),
            ("order", "desc"),
            ("sort", "episode_order"),
        ];
        if let Some(after) = cursor.as_deref() {
            params.push(("after_than", after));
        }
        let response = api("/episodes", &params)?;
        for row in resources(&response)? {
            // Keep the anonymous policy even if the server ignores a filter.
            if row["episode_status"].as_str() != Some("free_viewing") {
                continue;
            }
            if row["comic_id"].as_str() != Some(comic) {
                return Err("parse_error");
            }
            let episode = resource_id(row)?;
            if ids.insert(String::from(episode)) {
                rows.push((
                    format!("episode:{episode}"),
                    format!("{SITE}episodes/{episode}"),
                    row.clone(),
                ));
            }
        }
        let Some(next) = next_cursor(&response)? else {
            break;
        };
        if !cursors.insert(String::from(next)) {
            return Err("parse_error");
        }
        cursor = Some(String::from(next));
    }
    if rows.is_empty() {
        return Err("no_free_chapters");
    }
    let chapters = rows
        .iter()
        .map(|(id, url, row)| {
            let title = row["title"].as_str().ok_or("parse_error")?;
            let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), title.as_bytes());
            chapter.url = Some(url.as_bytes());
            chapter.language = Some(b"ja");
            chapter.published_at = row["published_at"].as_str().map(str::as_bytes);
            chapter.chapter_number = row["episode_order"]
                .as_u64()
                .and_then(|order| usize::try_from(order).ok())
                .map(ChapterNumber::Integer);
            Ok(chapter)
        })
        .collect::<Result<Vec<_>>>()?;
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::NewestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn label(request: &[u8], key: &str, fallback: &str) -> Result<String> {
    let catalog =
        Catalog::from_metadata(include_bytes!("../metadata.json")).map_err(|_| "internal_error")?;
    catalog
        .text(
            &Context::from_request(request),
            key,
            fallback,
            &mut [0; 512],
        )
        .map(String::from)
        .map_err(|_| "internal_error")
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, (&'static str, Option<String>)> {
    typed_chapters(request).map_err(|code| {
        if code == "no_free_chapters" {
            let fallback = "The site currently offers no publicly readable episodes.";
            let message = label(request, "error.no_free_chapters", fallback)
                .unwrap_or_else(|_| String::from(fallback));
            ("chapter_unavailable", Some(message))
        } else {
            (code, None)
        }
    })
}

fn chapter_failure((code, message): (&str, Option<String>)) -> u32 {
    match message {
        Some(message) => write_error("get_chapters", code, &message),
        None => port::write_failure("get_chapters", code),
    }
}

fn decode_order(key: &str) -> Result<[u8; 16]> {
    let mut bytes = [0; 18];
    if STANDARD.decode_slice(key, &mut bytes).ok() != Some(bytes.len()) || bytes[..2] != [4, 4] {
        return Err("parse_error");
    }
    let order: [u8; 16] = bytes[2..].try_into().map_err(|_| "parse_error")?;
    let mut seen = 0u16;
    for tile in order {
        let bit = 1u16.checked_shl(u32::from(tile)).ok_or("parse_error")?;
        if seen & bit != 0 {
            return Err("parse_error");
        }
        seen |= bit;
    }
    Ok(order)
}

fn hash_in_url(url: &Url) -> Option<alloc::borrow::Cow<'_, str>> {
    url.query_pairs()
        .find_map(|(key, value)| (key == "drm_hash").then_some(value))
}

fn get_pages(args: &Value) -> Result<Value> {
    let episode = arg_id(args, "chapterId", "episode:")?;
    let viewer = api(&format!("/episodes/{episode}/begin_reading"), &[])?;
    if viewer["episode_id"].as_str() != Some(episode) {
        return Err("parse_error");
    }
    if viewer["episode_status"].as_str() != Some("free_viewing") {
        return Err("chapter_locked");
    }
    if args.get("mangaId").is_some()
        && viewer["comic_id"].as_str() != Some(arg_id(args, "mangaId", "comic:")?)
    {
        return Err("invalid_request");
    }
    let entries = viewer["pages"]
        .as_array()
        .filter(|arr| !arr.is_empty())
        .ok_or("chapter_unavailable")?;
    let mut seen = BTreeSet::new();
    let pages = entries
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let id = resource_id(row)?;
            let url = row["page_image_url"]
                .as_str()
                .and_then(image_url)
                .filter(|url| url.path().starts_with("/pages/images/"))
                .ok_or("parse_error")?;
            if row["episode_id"].as_str() != Some(episode) || !seen.insert(id) {
                return Err("parse_error");
            }
            let hash = hash_in_url(&url);
            // The public viewer also returns drm_hash separately. Keep the signed
            // URL intact and reject conflicting metadata before exporting any pages.
            if let Some(key) = row["drm_hash"].as_str().filter(|key| !key.is_empty()) {
                if hash.as_deref() != Some(key) {
                    return Err("parse_error");
                }
            }
            if let Some(key) = hash {
                decode_order(&key)?;
            }
            Ok(json!({"id":format!("page:{episode}:{id}"),"index":index,
            "image":{"kind":"url","url":url.as_str()}}))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"pages":pages}))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| browse(&input["args"], true)),
    )
}
fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| browse(&input["args"], false)),
    )
}
fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let id = arg_id(&input["args"], "mangaId", "comic:")?;
            let row = api(&format!("/comics/{id}"), &[])?;
            if resource_id(&row)? != id {
                return Err("parse_error");
            }
            Ok(json!({"manga":manga(&row, true)?}))
        }),
    )
}
fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| get_pages(&input["args"])),
    )
}
fn run_get_image_request(request: &[u8]) -> u32 {
    let result = port::input(request).and_then(|input| {
        let args = &input["args"];
        let url = args["url"]
            .as_str()
            .and_then(image_url)
            .ok_or("invalid_request")?;
        let mut result = json!({"url":url.as_str(),"headers":{}});
        if let Some(hash) = hash_in_url(&url) {
            if !Context::from_request(request).supports(b"source_required_image_decode_wasm_v1") {
                return Err("host_feature_required");
            }
            let order = decode_order(&hash)?;
            result["requiredImageDecode"] = json!({"kind":"wasm_image_v1",
                "pixels":json!({"cols":4,"rows":4,"order":order}).to_string()});
        }
        Ok(result)
    });
    port::write_result("get_image_request", result)
}
fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        Ok(json!({"listings":[
            {"id":"title","name":label(request, "listing.title", "By title")?,"supportsPaging":true,"supportsFilters":false},
            {"id":"latest","name":label(request, "listing.latest", "Latest updates")?,"supportsPaging":true,"supportsFilters":false}
        ]}))
    }))
}
fn run_get_filters(request: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        port::input(request).and_then(|_| {
            let mut options = vec![json!({"value":"","label":label(request,"filter.all","All")?})];
            options.extend(
                genres::GENRES
                    .iter()
                    .map(|(value, label)| json!({"value":value,"label":label})),
            );
            Ok(json!({"useSearchForFilters":true,"filters":[{
                "id":"genre","name":label(request,"filter.genre","Genre")?,"type":"select",
                "scope":"search","default":"","options":options
            }]}))
        }),
    )
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}
