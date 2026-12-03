// Shared ABI entry points for a source whose catalogue contains one work.
#[path = "port_support.rs"]
#[allow(dead_code)]
mod port;

use alloc::{vec, vec::Vec};
use koma_source_sdk::{
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use port::{Node, Result};
use serde_json::{json, Value};
use url::Url;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: SOURCE_ID,
    name: TITLE,
    language: LANGUAGE,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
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
    filters: false,
    settings: false,
    home: false,
    credentials: false,
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 128 * 1024,
    http_out: HTTP_BYTES,
    body: BODY_BYTES,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

fn localized<'a>(
    request: &[u8],
    key: &str,
    fallback: &str,
    buffer: &'a mut [u8],
) -> Result<&'a str> {
    Catalog::from_metadata(METADATA)
        .and_then(|catalog| catalog.text(&Context::from_request(request), key, fallback, buffer))
        .map_err(|_| "internal_error")
}

fn cursor(args: &Value) -> Result<Option<&str>> {
    let Some(page) = args.get("page").filter(|page| !page.is_null()) else {
        return Ok(None);
    };
    let page = page.as_object().ok_or("invalid_request")?;
    match page.get("cursor") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(cursor)) => Ok((!cursor.is_empty()).then_some(cursor.as_str())),
        _ => Err("invalid_request"),
    }
}

fn work_item(cover: &str) -> Value {
    json!({
        "id": WORK_ID, "title": WORK_TITLE, "language": LANGUAGE,
        "authors": [CREATOR], "artists": [CREATOR], "status": STATUS,
        "contentRating": "safe", "cover": {"kind": "url", "url": cover},
        "links": [{"kind": "source", "url": HOME}],
    })
}

fn browse(args: &Value, query: &str) -> Result<Value> {
    let query = query.trim().to_lowercase();
    if cursor(args)?.is_some()
        || ![TITLE, WORK_TITLE, SEARCH_ALIAS]
            .iter()
            .any(|title| !title.is_empty() && title.to_lowercase().contains(&query))
    {
        return Ok(port::items(Vec::new(), None));
    }
    Ok(port::items(vec![work_item(COVER)], None))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            browse(args, args["query"].as_str().unwrap_or_default())
        }),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).and_then(|_| {
            let mut buffer = [0; 128];
            let name = localized(request, "listing.popular", "Comic", &mut buffer)?;
            Ok(json!({"listings": [{
                "id": "popular", "name": name, "supportsPaging": false, "supportsFilters": false,
            }]}))
        }),
    )
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("popular") {
                return Err("invalid_request");
            }
            browse(args, "")
        }),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            require_work(&input["args"])?;
            let mut item = work_item(detail_cover()?.as_str());
            let mut buffer = [0; 1024];
            item["description"] = json!(localized(
                request,
                "source.description",
                DESCRIPTION,
                &mut buffer
            )?);
            Ok(json!({"manga": item}))
        }),
    )
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK_ID))
        .then_some(())
        .ok_or("invalid_request")
}

fn chapter_key(args: &Value) -> Result<&str> {
    if args.get("mangaId").is_some() {
        require_work(args)?;
    }
    args["chapterId"]
        .as_str()
        .and_then(|id| id.strip_prefix(CHAPTER_PREFIX))
        .filter(|key| !key.is_empty())
        .ok_or("invalid_request")
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters": [], "useSearchForFilters": false})),
    )
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = resolve_image(raw)?;
            Ok(json!({"url": url.as_str(), "headers": {}}))
        }),
    )
}
