use super::catalogue::*;
use alloc::{format, string::ToString, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    host,
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::{Node, Result};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://www.dashasenhaus.com/";
const RATING: &str = "safe";
const DESCRIPTION: &str = "Rabbit siblings Hans and Greta share their world with a fairy named Gaby. Mexican cartoonist J. C. Estrada follows their everyday antics and small adventures in a lighthearted comic strip.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.dashasenhaus.es.koma",
    name: "Das Hasenhaus",
    language: "es",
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
    payload: 224 * 1024,
    http_out: 768 * 1024,
    body: 512 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("dashasenhaus_es", typed_chapters, chapter_failure);

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
            .map_err(|_| "internal_error")?;
        let mut label = [0; 128];
        let name = catalog.text(
            &Context::from_request(request), "listing.popular", "Comics", &mut label,
        ).map_err(|_| "internal_error")?;
        Ok(json!({"listings":[{"id":"popular","name":name,"supportsPaging":false,"supportsFilters":false}]}))
    }))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            browse(args, args["query"].as_str().unwrap_or(""), request)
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
            Ok(browse(args, "", request))
        }),
    )
}

use alloc::{collections::BTreeSet, vec};
use koma_source_sdk::source_protocol;

const WORK: &str = "manga:dashasenhaus";
const AUTHOR: &str = "J. C. Estrada";
const TITLE: &str = "Das Hasenhaus";
const ALIAS: &str = "La Casa de los Conejos";
const ARCHIVE: &str = "https://www.dashasenhaus.com/archivo-de-tiras/";
const COVER: &str = "https://www.dashasenhaus.com/wp-content/uploads/2022/06/Portada-Das-Hasenhaus-Komikus-2021-01.jpg";
const PAGE_LIMIT: usize = 100;

fn site_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = port::absolute(base, raw).ok()?;
    if !matches!(
        url.host_str(),
        Some("www.dashasenhaus.com" | "dashasenhaus.com")
    ) || url.port().is_some()
    {
        return None;
    }
    url.set_host(Some("www.dashasenhaus.com")).ok()?;
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

// nginx refuses the generic client UA for both WordPress documents and uploads.
fn document(url: &str) -> Result<Node> {
    let html = port::request(
        url,
        "GET",
        json!({"Accept":"text/html","User-Agent":port::MOBILE_IMAGE_AGENT}),
        None,
    )?;
    Node::parse(&html)
}

fn image_headers() -> Value {
    json!({"User-Agent":port::MOBILE_IMAGE_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8","Referer":SITE})
}

fn manga(request: &[u8]) -> Value {
    let mut cover = json!({"kind":"url","url":COVER});
    // Clients without the public cover UA feature resolve this via get_image_request.
    if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
        cover["headers"] = image_headers();
    }
    json!({"id":WORK,"title":TITLE,"alternateTitles":[ALIAS],"language":"es",
        "contentRating":RATING,"authors":[AUTHOR],"artists":[AUTHOR],"status":"ongoing",
        "cover":cover,"links":[{"kind":"source","url":ARCHIVE},{"kind":"about","url":format!("{SITE}about/")}]})
}

fn browse(args: &Value, query: &str, request: &[u8]) -> Value {
    let query = search_key(query);
    let matches = args["page"]["cursor"].is_null()
        && [TITLE, ALIAS]
            .iter()
            .any(|title| search_key(title).contains(&query));
    port::items(
        if matches {
            vec![manga(request)]
        } else {
            Vec::new()
        },
        None,
    )
}

fn work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result("get_manga", port::input(request).and_then(|input| {
        work(&input["args"])?;
        let mut item = manga(request);
        item["description"] = json!("Das Hasenhaus, también conocida como La Casa de los Conejos, es una tira cómica de J. C. Estrada sobre los conejos Hans y Greta y el hada Gaby.");
        Ok(json!({"manga":item}))
    }))
}

fn archive() -> Result<Vec<Entry>> {
    let doc = document(ARCHIVE)?;
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for section in doc.all(".comic-archive-chapter-wrap")? {
        if host::check_cancel() {
            return Err("cancelled");
        }
        for row in section.all(".comic-list")? {
            let anchor = row.require(".comic-archive-title a[href]")?;
            let url = site_url(ARCHIVE, &anchor.attr_bounded("href", 512)?).ok_or("parse_error")?;
            let slug = slug(url.path()).ok_or("parse_error")?;
            if seen.insert(slug.to_string()) {
                let date =
                    date(&row.require(".comic-archive-date")?.text()?).ok_or("parse_error")?;
                entries.push(Entry(date, slug.to_string(), anchor.text()?));
            }
        }
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    sort_archive(&mut entries);
    Ok(entries)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    work(args)?;
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(PAGE_LIMIT as u64)
        .clamp(1, PAGE_LIMIT as u64) as usize;
    let (offset, entries) = match &args["page"]["cursor"] {
        Value::Null => (0, archive()?),
        Value::String(cursor) => decode_cursor(cursor)?,
        _ => return Err("invalid_request"),
    };
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    for (index, Entry(date, slug, title)) in entries.iter().take(limit).enumerate() {
        let path = format!("/comic/{slug}/");
        let id = format!("chapter:{path}");
        let url = format!("{SITE}{}", &path[1..]);
        let date = display_date(*date);
        let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), title.as_bytes());
        chapter.published_at = Some(date.as_bytes());
        chapter.language = Some(b"es");
        chapter.url = Some(url.as_bytes());
        writer
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: b"dashasenhaus",
                    position: (offset + index) as u64,
                },
            )
            .map_err(port::chapter_error)?;
    }
    if entries.len() <= limit {
        return writer
            .finish(ChapterPage::Complete)
            .map_err(port::chapter_error);
    }
    let next = encode_cursor(offset + limit, &entries[limit..])?;
    writer
        .finish(ChapterPage::NextCursor(next.as_bytes()))
        .map_err(port::chapter_error)
}

fn image_url(base: &str, raw: &str) -> Result<Url> {
    site_url(base, raw)
        .filter(|url| url.path().starts_with("/wp-content/uploads/"))
        .ok_or("parse_error")
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args.get("mangaId").is_some() {
                work(args)?;
            }
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let slug = id
                .strip_prefix("chapter:")
                .and_then(slug)
                .ok_or("invalid_request")?;
            let chapter_url = format!("{SITE}comic/{slug}/");
            let doc = document(&chapter_url)?;
            let mut seen = BTreeSet::new();
            let mut pages = Vec::new();
            for image in doc.all("#comic img[src]")? {
                let url = image_url(&chapter_url, &image.attr("src")?)?;
                if seen.insert(url.to_string()) {
                    pages.push(port::page(pages.len(), id, url));
                }
            }
            if pages.is_empty() {
                return Err("chapter_unavailable");
            }
            Ok(json!({"pages":pages}))
        }),
    )
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = image_url(SITE, raw).map_err(|_| "invalid_request")?;
            Ok(json!({"url":url.as_str(),"headers":image_headers()}))
        }),
    )
}
