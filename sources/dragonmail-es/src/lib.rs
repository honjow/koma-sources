#![no_std]

extern crate alloc;
use alloc::{format, string::String, vec, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    host,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::Result;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://fadri.org/dragonmail/";
const DESCRIPTION: &str = "Dragon Mail is a Spanish-language fantasy webcomic that Fadri began in 2005. It combines adventure and comedy, and the author's archive divides the main story into seven numbered installments and two interludes.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "org.fadri.dragonmail.es.koma",
    name: "Dragon Mail",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "es",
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

koma_source_sdk::koma_source_exports!("dragonmail_es", typed_chapters, chapter_failure);

use port::Node;

const WORK: &str = "manga:/dragonmail/";
const COVER: &str = "https://fadri.org/dragonmail/images/_Update125x125.jpg";
const ARCHIVE: &str = "https://fadri.org/dragonmail/archivo.php?lg=es";

struct Group {
    title: String,
    pages: Vec<u32>,
}

fn page_number_from_url(url: &Url) -> Option<u32> {
    if url.scheme() != "https"
        || url.host_str() != Some("fadri.org")
        || url.path() != "/dragonmail/"
    {
        return None;
    }
    let mut page = None;
    let mut spanish = false;
    let mut main_story = false;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "pg" => page = value.parse::<u32>().ok().filter(|p| *p > 0),
            "lg" => spanish = value == "es",
            "sec" => main_story = value == "cmc",
            _ => {}
        }
    }
    page.filter(|_| spanish && main_story)
}

fn viewer(number: u32) -> String {
    format!("{SITE}?pg={number}&lg=es&sec=cmc")
}

fn decode_html_lossless(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    while !rest.is_empty() {
        match core::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                break;
            }
            Err(err) => {
                let (valid, after) = rest.split_at(err.valid_up_to());
                if let Ok(prefix) = core::str::from_utf8(valid) {
                    out.push_str(prefix);
                }
                if let Some((&bad, tail)) = after.split_first() {
                    // Legacy pages embed Latin-1 characters (for instance 0xf1 in comments)
                    // inside UTF-8-declared HTML; map stray single bytes as Latin-1 codepoints.
                    out.push(bad as char);
                    rest = tail;
                } else {
                    break;
                }
            }
        }
    }
    out
}

fn fetch_html_once(url: &str) -> Result<String> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    let envelope = json!({
        "version": 1,
        "method": "GET",
        "url": url,
        "headers": {
            "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
            "User-Agent": port::MOBILE_IMAGE_AGENT
        },
        "responseKind": "bodyText",
        "timeoutMs": 15000
    });
    let req = serde_json::to_vec(&envelope).map_err(|_| "internal_error")?;
    let len = host::http_request(&req, http_out()).map_err(|_| "network_error")?;
    let body_len = source_protocol::body(&http_out()[..len], body_buf())?;
    Ok(decode_html_lossless(&body_buf()[..body_len]))
}

fn get_html(url: &str) -> Result<String> {
    match fetch_html_once(url) {
        Err("network_error") => fetch_html_once(url),
        result => result,
    }
}

fn archive() -> Result<Vec<Group>> {
    let document = Node::parse(&get_html(ARCHIVE)?)?;
    // Headers and anchors are siblings in the original archive. Read them in
    // document order to retain both interludes and the site's group boundaries.
    let rows = document.all(".barrita2 > div[align=center], .barrita2 > a[href*='sec=cmc']")?;
    let mut groups: Vec<Group> = Vec::new();
    let mut active = false;
    let mut previous = 0;
    for row in rows {
        if host::check_cancel() {
            return Err("cancelled");
        }
        if let Some(page) = row.attr("href").ok().and_then(|href| {
            port::absolute(SITE, &href)
                .ok()
                .as_ref()
                .and_then(page_number_from_url)
        }) {
            if !active || page <= previous {
                return Err("parse_error");
            }
            groups.last_mut().ok_or("parse_error")?.pages.push(page);
            previous = page;
        } else {
            let title = row.text()?;
            active = title.contains("Envío") || title.starts_with("Intermezzo");
            if active {
                groups.push(Group {
                    title,
                    pages: Vec::new(),
                });
            }
        }
    }
    if groups.is_empty() || groups.iter().any(|group| group.pages.is_empty()) {
        return Err("parse_error");
    }
    Ok(groups)
}

fn work() -> Value {
    json!({"id":WORK,"title":"Dragon Mail","language":"es","contentRating":"safe",
        "authors":["Fadri"],"tags":["Fantasía","Acción","Humor"],
        "description":"Dragon Mail es un webcómic de fantasía de Fadri, iniciado en 2005. Su historia combina aventuras, acción y humor.",
        "cover":{"kind":"url","url":COVER,"headers":{}},"links":[{"kind":"source","url":SITE}]})
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if !args["page"]["cursor"].is_null() {
                return Ok(port::items(Vec::new(), None));
            }
            let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
            let found = "dragon mail".contains(&query)
                || archive()?
                    .iter()
                    .any(|group| group.title.to_lowercase().contains(&query));
            Ok(port::items(
                if found { vec![work()] } else { Vec::new() },
                None,
            ))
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
                    vec![work()]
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
            let page = Node::parse(&get_html(&format!("{SITE}?lg=es"))?)?;
            if !page.require("title")?.text()?.starts_with("Dragon Mail") {
                return Err("parse_error");
            }
            Ok(json!({"manga":work()}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    require_work(&port::input(request)?["args"])?;
    let groups = archive()?;
    let keys: Vec<_> = groups
        .iter()
        .map(|group| {
            let number = group.pages[0];
            (format!("group:{number}"), viewer(number))
        })
        .collect();
    let chapters: Vec<_> = groups
        .iter()
        .zip(&keys)
        .enumerate()
        .map(|(index, (group, (id, url)))| {
            let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), group.title.as_bytes());
            chapter.chapter_number = Some(ChapterNumber::Integer(index + 1));
            chapter.language = Some(b"es");
            chapter.page_count = Some(group.pages.len());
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
    port::write_result("get_pages", port::input(request).and_then(|input| {
        let args = &input["args"];
        if args.get("mangaId").is_some() {
            require_work(args)?;
        }
        let first = args["chapterId"].as_str().and_then(|id| id.strip_prefix("group:"))
            .and_then(|n| n.parse::<u32>().ok()).ok_or("invalid_request")?;
        let group = archive()?.into_iter().find(|group| group.pages[0] == first).ok_or("not_found")?;
        let pages: Vec<_> = group.pages.into_iter().enumerate().map(|(index, number)| {
            json!({"id":format!("page:{number}"),"index":index,"image":{"kind":"url","url":viewer(number)}})
        }).collect();
        Ok(json!({"pages":pages}))
    }))
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let raw = args["url"].as_str().ok_or("invalid_request")?;
            if raw == COVER {
                return Ok(json!({
                    "url": COVER,
                    "headers": {
                        "Referer": SITE,
                        "User-Agent": port::MOBILE_IMAGE_AGENT,
                        "Accept": "image/avif,image/webp,image/png,image/jpeg,*/*;q=0.8"
                    }
                }));
            }
            let url = Url::parse(raw).map_err(|_| "invalid_request")?;
            let number = page_number_from_url(&url).ok_or("invalid_request")?;
            let page_id = format!("page:{number}");
            if args["pageId"].as_str() != Some(&page_id) {
                return Err("invalid_request");
            }
            let referer = viewer(number);
            let doc = Node::parse(&get_html(&referer)?)?;
            let image = doc.require("img[src^='/dragonmail/comic/']")?.attr("src")?;
            let image = port::absolute(SITE, &image)?;
            if image.scheme() != "https"
                || image.host_str() != Some("fadri.org")
                || !image.path().starts_with("/dragonmail/comic/")
            {
                return Err("parse_error");
            }
            Ok(json!({
                "url": image.as_str(),
                "headers": {
                    "Referer": SITE,
                    "User-Agent": port::MOBILE_IMAGE_AGENT,
                    "Accept": "image/avif,image/webp,image/png,image/jpeg,*/*;q=0.8"
                }
            }))
        }),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).map(|_| {
            json!({"listings":[
                {"id":"main","name":"Dragon Mail","supportsPaging":false,"supportsFilters":false}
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
