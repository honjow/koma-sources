use super::{
    description::{DESCRIPTION, METADATA},
    order::{slot, Slot},
};
use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use port::{Node, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;
use wordpress::Rendered;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../wordpress_rest_pages.rs"]
mod wordpress;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://humormecomic.com/";
const HOME: &str = "https://humormecomic.com/fr/";
const BROWSER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const WORK: &str = "manga:humor-me";
const CHAPTER_PREFIX: &str = "chapter:humor-me:";
const COVER: &str = "https://humormecomic.com/wp-content/uploads/2023/05/fr_0001-1.jpg";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.humormecomic.fr.koma",
    name: "Humor Me",
    language: "fr",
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
    payload: 384 * 1024, http_out: 512 * 1024, body: 256 * 1024,
    http_req: 4096, scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

#[derive(Deserialize)]
struct Entry {
    id: u32,
    slug: String,
    link: String,
    title: Rendered,
}

#[derive(Deserialize)]
struct Comic {
    id: u32,
    slug: String,
    link: String,
    content: Rendered,
}

fn work_item() -> Value {
    json!({
        "id":WORK, "title":"Humor Me", "authors":["Marvin"], "artists":["Marvin"],
        "language":"fr", "status":"ongoing", "contentRating":"safe",
        "cover":{"kind":"url","url":COVER}, "links":[{"kind":"source","url":HOME}]
    })
}

fn localized<'a>(request: &[u8], key: &str, fallback: &str, out: &'a mut [u8]) -> Result<&'a str> {
    Catalog::from_metadata(METADATA)
        .and_then(|catalog| catalog.text(&Context::from_request(request), key, fallback, out))
        .map_err(|_| "internal_error")
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let mut buffer = [0; 128];
        let name = localized(request, "listing.popular", "Comics", &mut buffer)?;
        Ok(json!({"listings":[{"id":"popular","name":name,"supportsPaging":false,"supportsFilters":false}]}))
    }))
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            if input["args"]["listingId"].as_str() != Some("popular") {
                return Err("invalid_request");
            }
            Ok(port::items(
                if input["args"]["page"]["cursor"].is_null() {
                    vec![work_item()]
                } else {
                    Vec::new()
                },
                None,
            ))
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            let query = args["query"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .to_lowercase();
            let items = if args["page"]["cursor"].is_null()
                && ("humor me".contains(&query) || "marvin".contains(&query))
            {
                vec![work_item()]
            } else {
                Vec::new()
            };
            port::items(items, None)
        }),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            require_work(&input["args"])?;
            let mut item = work_item();
            item["description"] = json!(localized(
                request,
                "source.description",
                DESCRIPTION,
                &mut [0; 1024]
            )?);
            Ok(json!({"manga":item}))
        }),
    )
}

fn archive() -> Result<Vec<(Slot, Entry)>> {
    let mut entries = Vec::new();
    let mut ids = BTreeSet::new();
    let mut page = 1;
    loop {
        // Polylang ignores lang=fr here. Stable ID order also avoids ties on
        // publication dates. Reading order is recovered from the French routes below.
        let url = format!("{SITE}wp-json/wp/v2/comic?per_page=100&orderby=id&order=asc&_fields=id,link,slug,title&page={page}");
        let batch: Vec<Entry> = wordpress::page_with_headers(
            &url,
            page,
            json!({"Accept":"application/json","User-Agent":BROWSER_AGENT,"Referer":HOME}),
        )?;
        let complete = batch.len() < 100;
        if batch.len() > 100 {
            return Err("parse_error");
        }
        for entry in batch {
            if let Some(key) = slot(&entry.link, &entry.slug) {
                if entry.id > 0 && ids.insert(entry.id) {
                    entries.push((key, entry));
                }
            }
        }
        if complete {
            break;
        }
        page = page.checked_add(1).ok_or("parse_error")?;
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    entries.sort_unstable_by_key(|(key, entry)| (*key, entry.id));
    Ok(entries)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    if !args["page"]["cursor"].is_null() {
        return Err("invalid_request");
    }
    let entries = archive()?;
    let ids: Vec<_> = entries
        .iter()
        .map(|(_, entry)| format!("{CHAPTER_PREFIX}{}", entry.id))
        .collect();
    let chapters: Vec<_> = entries
        .iter()
        .zip(&ids)
        .map(|((key, entry), id)| {
            let title = if entry.slug == "chaptitre-14-p03" {
                "Chapitre 14 · P03"
            } else {
                entry.title.rendered.as_str()
            };
            let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), title.as_bytes());
            chapter.language = Some(b"fr");
            chapter.url = Some(entry.link.as_bytes());
            chapter.volume_number = Some(ChapterNumber::Integer(key.volume));
            chapter.chapter_number =
                (key.chapter > 0).then_some(ChapterNumber::Integer(key.chapter));
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::OldestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn image_url(raw: &str) -> Result<Url> {
    let mut url = port::absolute(SITE, raw)?;
    if url.host_str() != Some("humormecomic.com")
        || url.port().is_some()
        || !url.path().starts_with("/wp-content/uploads/")
    {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args.get("mangaId").is_some() {
                require_work(args)?;
            }
            let chapter = args["chapterId"].as_str().ok_or("invalid_request")?;
            let id = chapter
                .strip_prefix(CHAPTER_PREFIX)
                .and_then(|value| value.parse::<u32>().ok())
                .filter(|id| *id > 0)
                .ok_or("invalid_request")?;
            let url = format!("{SITE}wp-json/wp/v2/comic/{id}?_fields=id,link,slug,content");
            let response = port::request(
                &url,
                "GET",
                json!({"Accept":"application/json","User-Agent":BROWSER_AGENT,"Referer":HOME}),
                None,
            )?;
            let comic: Comic =
                serde_json::from_str(&response).map_err(|_| "parse_error")?;
            if comic.id != id || slot(&comic.link, &comic.slug).is_none() {
                return Err("chapter_unavailable");
            }
            let doc = Node::parse(&comic.content.rendered)?;
            let mut pages = Vec::new();
            let mut seen = BTreeSet::new();
            for image in doc.all("img[src]")? {
                if let Ok(url) = image_url(&image.attr("src")?) {
                    if seen.insert(url.clone()) {
                        pages.push(port::page(pages.len(), chapter, url));
                    }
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
            let url = image_url(raw).map_err(|_| "invalid_request")?;
            Ok(json!({
                "url":url.as_str(),
                "headers":{
                    "User-Agent":BROWSER_AGENT,
                    "Accept":"image/avif,image/webp,image/*,*/*;q=0.8",
                    "Referer":HOME,
                }
            }))
        }),
    )
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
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

koma_source_sdk::koma_source_exports!("humorme_fr", typed_chapters, chapter_failure);
