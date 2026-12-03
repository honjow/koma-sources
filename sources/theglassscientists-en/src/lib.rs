#![no_std]

const ID: &str = "com.theglassscientists.en.koma";
const NAME: &str = "The Glass Scientists";
const BASE: &str = "https://www.theglassscientists.com";
const AUTHOR: &str = "Sage Cotugno";
const RATING: &str = "suggestive";
const DESCRIPTION: &str = "In Victorian London, Henry Jekyll founds a society to rehabilitate the reputation of so-called mad scientists while keeping his own secret about Hyde. Sage Cotugno reimagines Dr Jekyll and Mr Hyde in this English-language fantasy, recommended by the creator for readers aged 13 and up.";

extern crate alloc;

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    host,
    image_headers::DEFAULT_HTTP_USER_AGENT,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port_support;
use port_support::{Node, Result};

mod site;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: "en",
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
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 128 * 1024, http_out: 2 * 1024 * 1024, body: 1024 * 1024,
    http_req: 4096, scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

struct Work {
    id: &'static str,
    title: &'static str,
    archive: &'static str,
    cover: &'static str,
    description: &'static str,
}

struct Episode {
    path: String,
    title: String,
    page_count: usize,
}

fn agent() -> &'static str {
    core::str::from_utf8(DEFAULT_HTTP_USER_AGENT).unwrap_or_default()
}

fn document(url: &str) -> Result<Node> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    let request = json!({
        "version":1, "method":"GET", "url":url, "responseKind":"bodyText",
        "headers":{"User-Agent":agent(),"Accept":"text/html"}
    });
    let request = serde_json::to_vec(&request).map_err(|_| "internal_error")?;
    let len = host::http_request(&request, http_out()).map_err(|_| "network_error")?;
    let len = source_protocol::body(&http_out()[..len], body_buf())?;
    // Preserve ASCII markup and URLs even when an older page contains stray legacy bytes.
    Node::parse(&String::from_utf8_lossy(&body_buf()[..len]))
}

fn site_path(base: &str, raw: &str) -> Result<String> {
    let url = port_support::absolute(base, raw)?;
    let expected = Url::parse(BASE).map_err(|_| "internal_error")?;
    if url.host_str() != expected.host_str()
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("parse_error");
    }
    Ok(url.path().to_string())
}

fn image_url(base: &str, raw: &str) -> Result<String> {
    let mut url = port_support::absolute(base, raw)?;
    if url.port().is_some() || url.fragment().is_some() || !site::is_image(&url) {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    Ok(url.to_string())
}

fn referer() -> String {
    format!("{BASE}/")
}

fn card(work: &Work, request: &[u8]) -> Value {
    let mut headers = json!({"Referer":referer()});
    if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
        headers["User-Agent"] = json!(agent());
    }
    json!({
        "id":work.id, "title":work.title, "language":"en", "contentRating":RATING,
        "cover":{"kind":"url","url":work.cover,"headers":headers},
        "links":[{"kind":"source","url":work.archive}]
    })
}

fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn work_by_id(id: &str) -> Result<&'static Work> {
    site::WORKS
        .iter()
        .find(|work| work.id == id)
        .ok_or("not_found")
}

fn arg<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 4096)
        .ok_or("invalid_request")
}

fn run_get_listings(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_listings",
        port_support::input(r).map(|_| {
            let listings: Vec<_> = site::WORKS.iter().map(|work| json!({
            "id":work.id, "name":work.title, "supportsPaging":false, "supportsFilters":false
        })).collect();
            json!({"listings":listings})
        }),
    )
}

fn run_get_manga_list(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_manga_list",
        port_support::input(r).and_then(|v| {
            let args = &v["args"];
            let work = work_by_id(arg(args, "listingId")?)?;
            if !args["page"]["cursor"].is_null() {
                return Err("invalid_request");
            }
            Ok(port_support::items(alloc::vec![card(work, r)], None))
        }),
    )
}

fn run_search(r: &[u8]) -> u32 {
    port_support::write_result(
        "search",
        port_support::input(r).and_then(|v| {
            let args = &v["args"];
            let query = args["query"]
                .as_str()
                .filter(|q| q.len() <= 300)
                .ok_or("invalid_request")?;
            if !args["page"]["cursor"].is_null() {
                return Err("invalid_request");
            }
            let query = normalized(query);
            let mut items = Vec::new();
            for work in site::WORKS {
                if normalized(work.title).contains(&query)
                    || site::episodes(work)?
                        .iter()
                        .any(|episode| normalized(&episode.title).contains(&query))
                {
                    items.push(card(work, r));
                }
            }
            Ok(port_support::items(items, None))
        }),
    )
}

fn run_get_manga(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_manga",
        port_support::input(r).and_then(|v| {
            let work = work_by_id(arg(&v["args"], "mangaId")?)?;
            let mut manga = card(work, r);
            manga["description"] = json!(work.description);
            manga["authors"] = json!([AUTHOR]);
            Ok(json!({"manga":manga}))
        }),
    )
}

fn run_get_chapters(r: &[u8]) -> ChapterResult<'static, &'static str> {
    let v = port_support::input(r)?;
    let work = work_by_id(arg(&v["args"], "mangaId")?)?;
    let episodes = site::episodes(work)?;
    let urls: Vec<_> = episodes
        .iter()
        .map(|episode| format!("{BASE}{}", episode.path))
        .collect();
    let chapters: Vec<_> = episodes
        .iter()
        .zip(&urls)
        .enumerate()
        .map(|(index, (episode, url))| {
            let mut chapter = Chapter::new(
                episode.path.as_bytes(),
                work.id.as_bytes(),
                episode.title.as_bytes(),
            );
            chapter.url = Some(url.as_bytes());
            chapter.chapter_number = Some(ChapterNumber::Integer(index + 1));
            chapter.language = Some(b"en");
            chapter.page_count = Some(episode.page_count);
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), r, ChapterOrder::OldestFirst, &chapters)
        .map_err(port_support::chapter_error)
}

fn chapter_failure(code: &str) -> u32 {
    port_support::write_failure("get_chapters", code)
}

fn run_get_pages(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_pages",
        port_support::input(r).and_then(|v| site::pages(arg(&v["args"], "chapterId")?)),
    )
}

fn run_get_image_request(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_image_request",
        port_support::input(r).and_then(|v| {
            let args = &v["args"];
            let (url, referer) = site::resolve(arg(args, "url")?, args["pageId"].as_str())?;
            Ok(json!({"url":url,"headers":{"Referer":referer,"User-Agent":agent()}}))
        }),
    )
}

fn run_get_filters(r: &[u8]) -> u32 {
    port_support::write_result(
        "get_filters",
        port_support::input(r).map(|_| json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error(
        "get_settings",
        "not_implemented",
        "The source has no settings.",
    )
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error(
        "get_home",
        "not_implemented",
        "The source has no separate home page.",
    )
}

koma_source_sdk::koma_source_exports!("theglassscientists_en", typed_chapters, chapter_failure);
