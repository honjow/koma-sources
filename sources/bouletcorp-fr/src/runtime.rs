use super::catalogue::*;
use alloc::{format, string::ToString, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterResponse, ChapterResult},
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

const SITE: &str = "https://www.bouletcorp.com/";
const RATING: &str = "suggestive";
const DESCRIPTION: &str = "Boulet began posting comics on his blog in 2004. Delcourt collected them as Notes, while Rogatons brings together shorter strips he originally shared on Instagram.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.bouletcorp.fr.koma",
    name: "Bouletcorp",
    language: "fr",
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
    payload: 384 * 1024,
    http_out: 2048 * 1024,
    body: 1536 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("bouletcorp_fr", typed_chapters, chapter_failure);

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

use alloc::collections::BTreeSet;
use koma_source_sdk::chapters::ChapterOrder;

struct Work {
    key: &'static str,
    id: &'static str,
    title: &'static str,
    cover: &'static str,
}

const WORKS: [Work; 2] = [
    Work {
        key: "notes",
        id: "manga:notes",
        title: "Notes",
        cover: "https://admin.bouletcorp.com/uploads/20260105_Babyblues01_5d62023774.jpg",
    },
    Work {
        key: "rogatons",
        id: "manga:rogatons",
        title: "Rogatons",
        cover: "https://admin.bouletcorp.com/uploads/Anneaux01_7e495b29cd.png",
    },
];
const ARCHIVE: &str = "https://www.bouletcorp.com/archives";
const AUTHOR: &str = "Boulet";

fn image_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = port::absolute(base, raw).ok()?;
    if url.host_str() != Some("admin.bouletcorp.com")
        || url.port().is_some()
        || !url.path().starts_with("/uploads/")
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

fn manga(work: &Work, request: &[u8]) -> Value {
    json!({"id":work.id,"title":work.title,"language":"fr","contentRating":RATING,
        "authors":[AUTHOR],"artists":[AUTHOR],"status":"ongoing",
        "cover":cover(work.cover, request),
        "links":[{"kind":"source","url":ARCHIVE}]})
}

fn work_from_args(args: &Value) -> Result<&'static Work> {
    WORKS
        .iter()
        .find(|work| args["mangaId"].as_str() == Some(work.id))
        .ok_or("invalid_request")
}

fn browse(args: &Value, request: &[u8], query: &str) -> Value {
    let items = if args["page"]["cursor"].is_null() {
        WORKS
            .iter()
            .filter(|work| work.title.to_lowercase().contains(query) || "boulet".contains(query))
            .map(|work| manga(work, request))
            .collect()
    } else {
        Vec::new()
    };
    port::items(items, None)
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
            let work = work_from_args(&input["args"])?;
            let doc = Node::parse(&port::get("https://www.bouletcorp.com/about")?)?;
            let about = doc.require(".text-background")?;
            let author = about.require("header")?.text()?;
            let description = about
                .all("section > p")?
                .into_iter()
                .filter_map(|p| p.text().ok())
                .find(|description| description.contains(&format!("«{}»", work.title)))
                .ok_or("parse_error")?;
            let mut result = manga(work, request);
            result["description"] = json!(format!("{description}\n\n{author}"));
            Ok(json!({"manga":result}))
        }),
    )
}

fn archive(work: &Work) -> Result<Vec<Entry>> {
    let doc = Node::parse(&port::get(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    let selector = format!("a[href^='/{}/']", work.key);
    for anchor in doc.all(&selector)? {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let raw = anchor.attr("href")?;
        let path = raw.trim_end_matches('/');
        let date = archive_date(path, work.key)
            .ok_or("parse_error")?
            .replace('/', "-");
        if !seen.insert(path.to_string()) {
            continue;
        }
        let text = anchor.text()?;
        let title = text.strip_suffix(&date).unwrap_or(&text).trim();
        entries.push(Entry {
            id: format!("chapter:{path}"),
            title: if title.is_empty() {
                date.clone()
            } else {
                title.to_string()
            },
            url: format!("{SITE}{}", &path[1..]),
            date,
        });
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    sort_archive(&mut entries);
    Ok(entries)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let work = work_from_args(&input["args"])?;
    let entries = archive(work)?;
    let chapters: Vec<_> = entries
        .iter()
        .map(|row| {
            let mut chapter =
                Chapter::new(row.id.as_bytes(), work.id.as_bytes(), row.title.as_bytes());
            chapter.language = Some(b"fr");
            chapter.url = Some(row.url.as_bytes());
            chapter.published_at = Some(row.date.as_bytes());
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::NewestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let path = id.strip_prefix("chapter:").ok_or("invalid_request")?;
            let work = WORKS
                .iter()
                .find(|work| archive_date(path, work.key).is_some())
                .ok_or("invalid_request")?;
            if args.get("mangaId").is_some() && args["mangaId"].as_str() != Some(work.id) {
                return Err("invalid_request");
            }
            let url = format!("{SITE}{}", &path[1..]);
            let doc = Node::parse(&port::get(&url)?)?;
            let mut seen = BTreeSet::new();
            let mut pages = Vec::new();
            for image in doc.all(".img-container img[src]")? {
                let image = image_url(&url, &image.attr("src")?).ok_or("parse_error")?;
                if seen.insert(image.to_string()) {
                    pages.push(port::page(pages.len(), id, image));
                }
            }
            if pages.is_empty() {
                return Err("chapter_unavailable");
            }
            Ok(json!({"pages":pages}))
        }),
    )
}
