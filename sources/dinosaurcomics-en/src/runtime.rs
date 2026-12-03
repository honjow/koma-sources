use super::catalogue::*;
use alloc::{format, string::String, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterResult},
    host,
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::{Node, Result};

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://www.qwantz.com/";
const RATING: &str = "safe";
const DESCRIPTION: &str = "Dinosaur Comics is an English-language comic strip that Canadian cartoonist Ryan North began publishing in 2003. It reuses the same panels of dinosaurs, with changing dialogue about language, popular culture, and other subjects.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.qwantz.dinosaurcomics.en.koma",
    name: "Dinosaur Comics",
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
    filters: false,
    home: false,
    settings: false,
    credentials: false,
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 96 * 1024,
    http_out: 2048 * 1024,
    body: 1024 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("dinosaurcomics_en", typed_chapters, chapter_failure);

fn image_headers() -> Value {
    json!({"User-Agent":port::MOBILE_IMAGE_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8","Referer":SITE})
}

fn cover(url: &str, request: &[u8]) -> Value {
    let mut cover = json!({"kind":"url","url":url});
    // On older hosts, leave resolution to get_image_request for the full headers.
    if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
        cover["headers"] = image_headers();
    }
    cover
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = image_url(SITE, raw).ok_or("invalid_request")?;
            Ok(json!({"url":url.as_str(),"headers":image_headers()}))
        }),
    )
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).and_then(|_| {
            let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
                .map_err(|_| "internal_error")?;
            let context = Context::from_request(request);
            let mut listings = Vec::new();
            let mut label = [0; 128];
            for (id, key, fallback) in [
                ("popular", "listing.popular", "Popular"),
                ("latest", "listing.latest", "Latest updates"),
            ] {
                let name = catalog
                    .text(&context, key, fallback, &mut label)
                    .map_err(|_| "internal_error")?;
                listings.push(
                    json!({"id":id,"name":name,"supportsPaging":false,"supportsFilters":false}),
                );
            }
            Ok(json!({"listings":listings}))
        }),
    )
}

use alloc::{collections::BTreeSet, vec};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use koma_source_sdk::chapters::{ChapterNumber, ChapterPage, ChapterPlacement, GroupedChapters};

const WORK: &str = "manga:qwantz";
const ARCHIVE: &str = "https://www.qwantz.com/archive.php";
const ABOUT: &str = "https://www.qwantz.com/about.php";
const COVER: &str = "https://www.qwantz.com/comics/comic2-02.png";
const DOCUMENT_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const PAGE_LIMIT: usize = 100;
fn site_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = port::absolute(base, raw).ok()?;
    if !matches!(url.host_str(), Some("www.qwantz.com" | "qwantz.com")) || url.port().is_some() {
        return None;
    }
    url.set_host(Some("www.qwantz.com")).ok()?;
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

fn image_url(base: &str, raw: &str) -> Option<Url> {
    site_url(base, raw).filter(|url| url.path().starts_with("/comics/"))
}

fn work_from_args(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn manga(request: &[u8]) -> Value {
    json!({"id":WORK,"title":"Dinosaur Comics","alternateTitles":["Qwantz"],"language":"en",
        "contentRating":RATING,"authors":["Ryan North"],"artists":["Ryan North"],"status":"ongoing",
        "cover":cover(COVER, request),
        "links":[{"kind":"source","url":ARCHIVE}]})
}

fn browse(args: &Value, request: &[u8], query: &str) -> Value {
    let found = args["page"]["cursor"].is_null()
        && ("dinosaur comics".contains(query) || "qwantz".contains(query));
    port::items(
        if found {
            vec![manga(request)]
        } else {
            Vec::new()
        },
        None,
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            browse(
                args,
                request,
                &args["query"].as_str().unwrap_or("").trim().to_lowercase(),
            )
        }),
    )
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if !matches!(args["listingId"].as_str(), Some("popular" | "latest")) {
                return Err("invalid_request");
            }
            Ok(browse(args, request, ""))
        }),
    )
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            work_from_args(&input["args"])?;
            let doc = Node::parse(&port::get(ABOUT)?)?;
            let text = doc.require(".container")?.text()?;
            let official = text
                .split_once("About Dinosaur Comics")
                .and_then(|(_, rest)| rest.split_once('.'))
                .map(|(first_sentence, _)| first_sentence.trim())
                .filter(|s| !s.is_empty())
                .ok_or("parse_error")?;
            let mut result = manga(request);
            result["description"] = json!(format!("{DESCRIPTION}\n\n{official}."));
            Ok(json!({"manga":result}))
        }),
    )
}

fn comic_url(number: u16) -> String {
    format!("{SITE}index.php?comic={number}")
}

fn archive() -> Result<Vec<u8>> {
    let doc = Node::parse(&port::get(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    // Select each month's direct date links so there are never thousands of
    // live host descriptors. Nested links in the archive text are not comics.
    for section in doc.all("ul.archive")? {
        if host::check_cancel() {
            return Err("cancelled");
        }
        for anchor in section.all("li > a[href*='comic=']:first-child")? {
            let url = site_url(ARCHIVE, &anchor.attr_bounded("href", 256)?).ok_or("parse_error")?;
            let id = url
                .query()
                .and_then(|query| query.strip_prefix("comic="))
                .and_then(number)
                .filter(|_| url.path() == "/index.php")
                .ok_or("parse_error")?;
            if seen.insert(id) {
                let date = parse_date(&anchor.text()?).ok_or("parse_error")?;
                entries.extend_from_slice(&Entry { id, date }.bytes());
            }
        }
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    if entries.len() / 4 > MAX_ARCHIVE_ENTRIES {
        return Err("result_too_large");
    }
    Ok(entries)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    work_from_args(args)?;
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(PAGE_LIMIT as u64)
        .clamp(1, PAGE_LIMIT as u64) as usize;
    // The host starts a fresh WASM instance per operation. The cursor carries
    // the compact parsed suffix, so continuation neither fetches nor parses HTML.
    // Counting the suffix from the oldest entry keeps positions steady as new
    // comics are published and distinguishes even out-of-order numeric IDs.
    let cursor = &args["page"]["cursor"];
    let bytes = if cursor.is_null() {
        archive()?
    } else {
        snapshot(cursor)?
    };
    let count = bytes.len() / 4;
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    for (index, chunk) in bytes.chunks_exact(4).take(limit).enumerate() {
        let entry = Entry::from_bytes(chunk.try_into().map_err(|_| "invalid_request")?)
            .ok_or("invalid_request")?;
        let (year, month, day) = entry.ymd();
        let date = format!("{year:04}-{month:02}-{day:02}");
        let title = format!("#{} · {date}", entry.id);
        let id = format!("chapter:qwantz:{:04}", entry.id);
        let url = comic_url(entry.id);
        let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), title.as_bytes());
        chapter.chapter_number = Some(ChapterNumber::Integer(usize::from(entry.id)));
        chapter.published_at = Some(date.as_bytes());
        chapter.language = Some(b"en");
        chapter.page_count = Some(1);
        chapter.url = Some(url.as_bytes());
        writer
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: b"qwantz",
                    position: (count - 1 - index) as u64,
                },
            )
            .map_err(port::chapter_error)?;
    }
    if count <= limit {
        return writer
            .finish(ChapterPage::Complete)
            .map_err(port::chapter_error);
    }
    let next = format!(
        "{CURSOR_PREFIX}{}",
        URL_SAFE_NO_PAD.encode(&bytes[limit * 4..])
    );
    writer
        .finish(ChapterPage::NextCursor(next.as_bytes()))
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args.get("mangaId").is_some() {
                work_from_args(args)?;
            }
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let no = id
                .strip_prefix("chapter:qwantz:")
                .and_then(number)
                .ok_or("invalid_request")?;
            let url = comic_url(no);
            // The mobile viewer uses blank.gif panel slices with CSS backgrounds.
            // The full-site document exposes the original as img.comic.
            let html = port::request(
                &url,
                "GET",
                json!({"Accept":"text/html","User-Agent":DOCUMENT_AGENT}),
                None,
            )?;
            let doc = Node::parse(&html)?;
            let image = doc.one("img.comic[src]").ok_or("chapter_unavailable")?;
            let image = image_url(&url, &image.attr("src")?).ok_or("parse_error")?;
            Ok(json!({"pages":[port::page(0,id,image)]}))
        }),
    )
}
