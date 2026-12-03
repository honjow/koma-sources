// Shared operations for one author archive with searchable chapter titles.
// Search results keep the collection's work ID so both entry points open the same catalog.
#[path = "port_support.rs"]
#[allow(dead_code)]
mod port;

use super::description::{DESCRIPTION, METADATA};
use alloc::{format, string::String, vec, vec::Vec};
use koma_source_sdk::{
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use port::{Node, Result};
use serde_json::{json, Value};
use url::Url;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const DESKTOP_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/*,*/*;q=0.8";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: SOURCE_ID,
    name: TITLE,
    language: LANGUAGE,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: DESCRIPTION,
    author: "Koma source contributors",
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
    payload: PAYLOAD_BYTES,
    http_out: HTTP_BYTES,
    body: BODY_BYTES,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

fn headers(accept: &str) -> Value {
    json!({"User-Agent": DESKTOP_USER_AGENT, "Accept": accept, "Referer": REFERER})
}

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
        Some(Value::String(token)) if !token.is_empty() => Ok(Some(token)),
        _ => Err("invalid_request"),
    }
}

fn work_item(request: &[u8]) -> Value {
    let mut cover = json!({"kind": "url", "url": COVER});
    // Older hosts obtain the image headers through get_image_request.
    if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
        cover["headers"] = headers(IMAGE_ACCEPT);
    }
    json!({
        "id": WORK_ID, "title": TITLE, "language": LANGUAGE,
        "authors": [CREATOR], "artists": [CREATOR], "status": STATUS,
        "contentRating": "safe", "cover": cover,
        "links": [{"kind": "source", "url": HOME}],
    })
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).and_then(|_| {
            let mut name = [0; 128];
            let name = localized(request, "listing.comics", "Comics", &mut name)?;
            Ok(json!({"listings": [{
                "id": "comics", "name": name, "supportsPaging": false, "supportsFilters": false,
            }]}))
        }),
    )
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("comics") {
                return Err("invalid_request");
            }
            let items = if cursor(args)?.is_none() {
                vec![work_item(request)]
            } else {
                Vec::new()
            };
            Ok(port::items(items, None))
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if cursor(args)?.is_some() {
                return Ok(port::items(Vec::new(), None));
            }
            let query = match args.get("query") {
                None => "",
                Some(value) => value.as_str().ok_or("invalid_request")?.trim(),
            };
            let mut work = work_item(request);
            let folded = query.to_lowercase();
            if !TITLE.to_lowercase().contains(&folded) && !CREATOR.to_lowercase().contains(&folded)
            {
                let Some(subtitle) = find_chapter(query)? else {
                    return Ok(port::items(Vec::new(), None));
                };
                work["subtitle"] = json!(subtitle);
            }
            Ok(port::items(vec![work], None))
        }),
    )
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK_ID))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            require_work(&input["args"])?;
            let mut item = work_item(request);
            let mut description = [0; 1024];
            item["description"] = json!(localized(
                request,
                "source.description",
                DESCRIPTION,
                &mut description,
            )?);
            Ok(json!({"manga": item}))
        }),
    )
}

fn chapter_key(args: &Value) -> Result<(&str, &str)> {
    if args.get("mangaId").is_some() {
        require_work(args)?;
    }
    let id = args["chapterId"].as_str().ok_or("invalid_request")?;
    let key = id
        .strip_prefix(CHAPTER_PREFIX)
        .filter(|key| !key.is_empty())
        .ok_or("invalid_request")?;
    Ok((id, key))
}

fn page_table(chapter: &str, images: Vec<Url>) -> Result<Value> {
    if images.is_empty() {
        return Err("chapter_unavailable");
    }
    let pages: Vec<_> = images
        .into_iter()
        .enumerate()
        .map(|(index, url)| port::page(index, chapter, url))
        .collect();
    Ok(json!({"pages": pages}))
}

#[allow(dead_code)]
fn plain_title(raw: &str) -> Result<String> {
    if raw.contains(['&', '<']) {
        Node::parse(&format!("<div id=title>{raw}</div>"))?
            .require("#title")?
            .text()
    } else {
        Ok(raw.trim().into())
    }
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = image_request_url(raw).ok_or("invalid_request")?;
            Ok(json!({"url": url.as_str(), "headers": headers(IMAGE_ACCEPT)}))
        }),
    )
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
fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}
