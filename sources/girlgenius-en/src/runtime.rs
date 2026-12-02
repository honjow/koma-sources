extern crate alloc;

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port_support;
use port_support::{Node, Result};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};

const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    home: false,
    filters: false,
    settings: false,
    credentials: false,
    image_request: IMAGE_REQUEST,
};

koma_source_sdk::koma_source_buffers! {
    payload: 256 * 1024, http_out: 3 * 1024 * 1024, body: 2 * 1024 * 1024,
    http_req: 16384, scratch: 16384,
}
koma_source_sdk::koma_source_helpers!();

fn message(request: &[u8], key: &str) -> String {
    let mut buffer = [0; 512];
    Catalog::from_metadata(include_bytes!("../metadata.json"))
        .and_then(|c| {
            c.text(&Context::from_request(request), key, key, &mut buffer)
                .map(String::from)
        })
        .unwrap_or_else(|_| String::from(key))
}

fn input(r: &[u8]) -> Result<Value> {
    source_protocol::request(r)?;
    if let Some(args) = source_protocol::direct(r, b"args")? {
        if let Some(page) = source_protocol::direct(args, b"page")? {
            source_protocol::direct(page, b"cursor")?;
        }
    }
    port_support::input(r)
}

fn arg<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v["args"][key]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 4096)
        .ok_or("invalid_request")
}

fn cursor(v: &Value) -> Result<usize> {
    match &v["args"]["page"]["cursor"] {
        Value::Null => Ok(1),
        c => c
            .as_str()
            .and_then(|s| s.parse().ok())
            .filter(|n| (1..=100_000).contains(n))
            .ok_or("invalid_request"),
    }
}

fn card(id: &str, title: &str, cover: Option<&str>, url: &str) -> Value {
    let cover = cover.map_or_else(
        || json!({"kind":"none"}),
        |url| json!({"kind":"url","url":url,"headers":{"Referer":format!("{BASE}/")}}),
    );
    json!({"id":id, "title":title, "cover":cover, "language":LANG,
        "contentRating":RATING, "links":[{"kind":"source","url":url}]})
}

fn listings(r: &[u8]) -> Value {
    let values: Vec<_> = LISTINGS
        .iter()
        .map(|id| {
            json!({
                "id":id, "name":message(r, &format!("listing.{id}")),
                "supportsPaging":*id != "latest", "supportsFilters":false
            })
        })
        .collect();
    json!({"listings":values})
}

fn result(r: &[u8], op: &str, value: Result<Value>) -> u32 {
    match value.and_then(|v| serde_json::to_vec(&v).map_err(|_| "internal_error")) {
        Ok(buf) if buf.len() <= payload_buf().len() => {
            payload_buf()[..buf.len()].copy_from_slice(&buf);
            write_success_payload(op, buf.len())
        }
        Ok(_) => write_error(
            op,
            "result_too_large",
            &message(r, "error.result_too_large"),
        ),
        Err(code) => write_error(op, code, &message(r, &format!("error.{code}"))),
    }
}

fn run_get_listings(r: &[u8]) -> u32 {
    result(r, "get_listings", input(r).map(|_| listings(r)))
}
fn run_get_manga_list(r: &[u8]) -> u32 {
    result(
        r,
        "get_manga_list",
        input(r).and_then(|v| browse(&v, false)),
    )
}
fn run_search(r: &[u8]) -> u32 {
    result(r, "search", input(r).and_then(|v| browse(&v, true)))
}
fn run_get_manga(r: &[u8]) -> u32 {
    result(
        r,
        "get_manga",
        input(r)
            .and_then(|v| details(&v))
            .map(|m| json!({"manga":m})),
    )
}
fn run_get_pages(r: &[u8]) -> u32 {
    result(r, "get_pages", input(r).and_then(|v| pages(&v)))
}
fn run_get_image_request(r: &[u8]) -> u32 {
    result(r, "get_image_request", input(r).and_then(|v| resolve(&v)))
}
fn run_get_filters(r: &[u8]) -> u32 {
    result(
        r,
        "get_filters",
        input(r).map(|_| json!({"filters":[],"useSearchForFilters":false})),
    )
}
fn run_get_settings(r: &[u8]) -> u32 {
    result(r, "get_settings", Err("unsupported"))
}
fn run_get_home(r: &[u8]) -> u32 {
    result(r, "get_home", Err("unsupported"))
}

struct Episode {
    id: String,
    title: String,
    url: String,
    number: Option<usize>,
    pages: Option<usize>,
    published: Option<String>,
}

fn chapter_result(r: &[u8]) -> ChapterResult<'static, &'static str> {
    let v = input(r)?;
    let id = arg(&v, "mangaId")?;
    let episodes = episodes(id)?;
    let chapters: Vec<_> = episodes
        .iter()
        .map(|e| {
            let mut chapter = Chapter::new(e.id.as_bytes(), id.as_bytes(), e.title.as_bytes());
            chapter.language = Some(LANG.as_bytes());
            chapter.url = Some(e.url.as_bytes());
            chapter.locked = Some(false);
            chapter.chapter_number = e.number.map(ChapterNumber::Integer);
            chapter.page_count = e.pages;
            chapter.published_at = e.published.as_deref().map(str::as_bytes);
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), r, ChapterOrder::OldestFirst, &chapters)
        .map_err(port_support::chapter_error)
}

fn run_get_chapters(r: &[u8]) -> ChapterResult<'static, (&'static str, String)> {
    chapter_result(r).map_err(|code| (code, message(r, &format!("error.{code}"))))
}

fn chapter_failure((code, msg): (&str, String)) -> u32 {
    write_error("get_chapters", code, &msg)
}

fn query(v: &Value) -> Result<&str> {
    v["args"]["query"]
        .as_str()
        .map(str::trim)
        .filter(|s| s.len() <= 300)
        .ok_or("invalid_request")
}

fn site_url(raw: &str) -> Result<Url> {
    let mut url = port_support::absolute(BASE, raw)?;
    let base = Url::parse(BASE).map_err(|_| "internal_error")?;
    if url.host_str() != base.host_str() || url.port().is_some() {
        return Err("invalid_request");
    }
    url.set_scheme("https").map_err(|_| "invalid_request")?;
    Ok(url)
}
