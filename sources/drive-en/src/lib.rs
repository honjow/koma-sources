#![no_std]

extern crate alloc;
use alloc::{format, string::String, vec, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    host,
    image_headers::DEFAULT_HTTP_USER_AGENT,
    runtime::Context,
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

const SITE: &str = "https://www.drivecomic.com/";
const DESCRIPTION: &str = "The Second Spanish Empire depends on stolen technology, and its makers are ready to go to war to get it back. Dave Kellett’s space opera follows the scout ship Machito as it searches for a species that can pilot starships in a remarkable way.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.drivecomic.en.koma",
    name: "Drive",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "en",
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
    filters: false,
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

koma_source_sdk::koma_source_exports!("drive_en", typed_chapters, chapter_failure);

use alloc::collections::BTreeSet;
use port::Node;

const WORK: &str = "manga:drive";
const INTRO: &str = "https://www.drivecomic.com/new-reader/";
const COVER: &str =
    "https://www.drivecomic.com/wp-content/uploads/2009/08/drive090815_1.01.001_thumb.jpg";
const FINAL_ACT_ONE: &str = "/comic/act-1-pg-181/";
const ACT_ONE_CARD: &str = "/wp-content/uploads/2015/08/END-ACT-1.jpg";
const ACTS: core::ops::RangeInclusive<u8> = 1..=5;

fn act_url(act: u8) -> String {
    format!("{SITE}acts/act-{act}/")
}

fn same_site(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("www.drivecomic.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

fn comic_path(url: &Url) -> Option<&str> {
    let path = url.path();
    let slug = path.strip_prefix("/comic/")?.strip_suffix('/')?;
    (same_site(url)
        && url.query().is_none()
        && url.fragment().is_none()
        && !slug.is_empty()
        && slug
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')))
    .then_some(path)
}

fn archive(act: u8) -> Result<Vec<Url>> {
    let url = act_url(act);
    let doc = Node::parse(&port::get(&url)?)?;
    let rows = doc.all(".comic-page-grid a.comic-grid-link")?;
    let mut seen = BTreeSet::new();
    let mut urls = Vec::new();
    for node in rows {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let entry = port::absolute(&url, &node.attr("href")?)?;
        let path = comic_path(&entry).ok_or("parse_error")?;
        if seen.insert(String::from(path)) {
            urls.push(entry);
        }
    }
    if urls.is_empty() {
        return Err("parse_error");
    }
    Ok(urls)
}

fn image_headers(referer: &str) -> Value {
    json!({"Referer":referer,
        "User-Agent":core::str::from_utf8(DEFAULT_HTTP_USER_AGENT).unwrap_or("Mozilla/5.0")})
}

fn work(request: &[u8]) -> Value {
    let mut cover = json!({"kind":"url","url":COVER});
    // The CDN rejected urllib's default identity in a live cover check.
    // Hosts supporting direct cover UA can bypass the resolver safely.
    if Context::from_request(request).supports(b"source_public_cover_user_agent_v1") {
        cover["headers"] = image_headers(INTRO);
    }
    json!({"id":WORK,"title":"Drive","language":"en","contentRating":"safe",
        "authors":["Dave Kellett"],"tags":["Science Fiction"],
        "cover":cover,"links":[{"kind":"source","url":INTRO}]})
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
            let found = "drive".contains(&query)
                || ACTS
                    .into_iter()
                    .any(|act| format!("act {act}").contains(&query));
            port::items(
                if found && args["page"]["cursor"].is_null() {
                    vec![work(request)]
                } else {
                    Vec::new()
                },
                None,
            )
        }),
    )
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("main") {
                return Err("invalid_request");
            }
            Ok(port::items(
                if args["page"]["cursor"].is_null() {
                    vec![work(request)]
                } else {
                    Vec::new()
                },
                None,
            ))
        }),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            require_work(&input["args"])?;
            let doc = Node::parse(&port::get(INTRO)?)?;
            let description = doc
                .require("#drive-content-area > .content-section")?
                .text()?;
            if description.is_empty() {
                return Err("parse_error");
            }
            let mut manga = work(request);
            manga["description"] = json!(description);
            Ok(json!({"manga":manga}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    require_work(&port::input(request)?["args"])?;
    let entries: Vec<_> = ACTS
        .map(|act| {
            (
                act,
                format!("act:{act}"),
                format!("Act {act}"),
                act_url(act),
            )
        })
        .collect();
    let chapters: Vec<_> = entries
        .iter()
        .map(|(act, id, title, url)| {
            let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), title.as_bytes());
            chapter.chapter_number = Some(ChapterNumber::Integer(usize::from(*act)));
            chapter.language = Some(b"en");
            chapter.url = Some(url.as_bytes());
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::OldestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args.get("mangaId").is_some() {
                require_work(args)?;
            }
            let act = args["chapterId"]
                .as_str()
                .and_then(|id| id.strip_prefix("act:"))
                .and_then(|n| n.parse::<u8>().ok())
                .filter(|n| ACTS.contains(n))
                .ok_or("invalid_request")?;
            let mut pages = Vec::new();
            for url in archive(act)? {
                let path = url.path();
                pages.push(json!({"id":format!("page:{path}"),"index":pages.len(),
                "image":{"kind":"url","url":url.as_str()}}));
                // The site's Act 1 finale has a second English unspliced image.
                // Give the card its own page without fetching 181 readers at entry.
                if act == 1 && path == FINAL_ACT_ONE {
                    pages.push(
                        json!({"id":format!("page:{path}:end-card"),"index":pages.len(),
                    "image":{"kind":"url","url":url.as_str()}}),
                    );
                }
            }
            Ok(json!({"pages":pages}))
        }),
    )
}

fn image_attributes(node: &Node, referer: &str) -> Option<Url> {
    for attr in ["data-src-img", "data-src", "src"] {
        if let Ok(raw) = node.attr(attr) {
            if let Ok(url) = port::absolute(referer, &raw) {
                if same_site(&url)
                    && url.path().starts_with("/wp-content/uploads/")
                    && !url.path().to_ascii_lowercase().ends_with(".gif")
                {
                    return Some(url);
                }
            }
        }
    }
    None
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let raw = args["url"].as_str().ok_or("invalid_request")?;
            if raw == COVER {
                return Ok(json!({"url":COVER,"headers":image_headers(INTRO)}));
            }
            let url = Url::parse(raw).map_err(|_| "invalid_request")?;
            let path = comic_path(&url).ok_or("invalid_request")?;
            let id = format!("page:{path}");
            let requested = args["pageId"].as_str().ok_or("invalid_request")?;
            let end_card =
                requested.strip_suffix(":end-card") == Some(id.as_str()) && path == FINAL_ACT_ONE;
            if requested != id && !end_card {
                return Err("invalid_request");
            }
            let doc = Node::parse(&port::get(url.as_str())?)?;
            let images = doc.all("#unspliced-comic .default-lang img")?;
            let image = images
                .iter()
                .filter_map(|node| image_attributes(node, url.as_str()))
                .find(|image| (image.path() == ACT_ONE_CARD) == end_card)
                .ok_or("chapter_unavailable")?;
            Ok(json!({"url":image.as_str(),"headers":image_headers(url.as_str())}))
        }),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).map(|_| {
            json!({"listings":[
                {"id":"main","name":"Drive","supportsPaging":false,"supportsFilters":false}
            ]})
        }),
    )
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}
