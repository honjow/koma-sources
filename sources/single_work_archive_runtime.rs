// ABI operations for a single official work with an HTML archive and lazy page images.
use super::{archive::*, provider::*};
use alloc::{collections::BTreeSet, format, vec, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterOrder, ChapterResponse, ChapterResult},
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
    language: "en",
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
    home: false,
    settings: false,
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

pub(super) fn same_site(base: &str, raw: &str) -> Result<Url> {
    let url = port::absolute(base, raw)?;
    if url.origin() != Url::parse(HOME).map_err(|_| "internal_error")?.origin() {
        return Err("parse_error");
    }
    Ok(url)
}

pub(super) fn page_locator(raw: &str) -> Result<Url> {
    let url = same_site(HOME, raw)?;
    if url.query().is_some() || !valid_permalink(&url) {
        return Err("parse_error");
    }
    Ok(url)
}

pub(super) fn read_pages(
    group: &Node,
    selector: &str,
    title_selector: Option<&str>,
) -> Result<Vec<ArchivePage>> {
    group
        .all(selector)?
        .into_iter()
        .map(|link| {
            let title = match title_selector {
                Some(selector) => link.require(selector)?.text()?,
                None => link.text()?,
            };
            Ok(ArchivePage {
                url: page_locator(&link.attr("href")?)?,
                title,
            })
        })
        .collect()
}

fn load_archive() -> Result<Vec<ArchiveGroup>> {
    let html = port::get(ARCHIVE_URL)?;
    let doc = Node::parse(&html)?;
    drop(html);
    let mut groups = parse_archive(&doc)?;
    deduplicate_pages(&mut groups);
    let mut keys = BTreeSet::new();
    if groups.is_empty()
        || groups.iter().any(|group| {
            group.key.is_empty()
                || group.title.is_empty()
                || group.pages.is_empty()
                || !keys.insert(group.key.as_str())
        })
    {
        return Err("parse_error");
    }
    Ok(groups)
}

fn first_batch(args: &Value) -> Result<bool> {
    if let Some(page) = args.get("page").filter(|page| !page.is_null()) {
        if let Some(number) = page.as_u64() {
            return Ok(number <= 1);
        }
        let page = page.as_object().ok_or("invalid_request")?;
        return match page.get("cursor") {
            None | Some(Value::Null) => Ok(true),
            Some(Value::String(cursor)) => Ok(cursor.is_empty()),
            _ => Err("invalid_request"),
        };
    }
    Ok(true)
}

fn localized<'a>(
    request: &[u8],
    key: &str,
    fallback: &str,
    buffer: &'a mut [u8],
) -> Result<&'a str> {
    let catalog = Catalog::from_metadata(METADATA).map_err(|_| "internal_error")?;
    catalog
        .text(&Context::from_request(request), key, fallback, buffer)
        .map_err(|_| "internal_error")
}

fn work_item(cover: &str) -> Value {
    json!({
        "id": WORK_ID, "title": TITLE, "language": SOURCE_INFO.language,
        "authors": AUTHORS, "artists": ARTISTS, "contentRating": SOURCE_INFO.content_rating,
        "status": "ongoing", "cover": {"kind": "url", "url": cover},
        "links": [{"kind": "source", "url": HOME}],
    })
}

fn browse(args: &Value, query: &str) -> Result<Value> {
    let query = query.trim().to_lowercase();
    if !first_batch(args)? || !TITLE.to_lowercase().contains(&query) {
        return Ok(port::items(vec![], None));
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

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            if input["args"]["mangaId"].as_str() != Some(WORK_ID) {
                return Err("invalid_request");
            }
            // Use the first official page's current sharing image for the detail cover.
            // Descriptions are editorial translations of official work information.
            let doc = Node::parse(&port::get(COVER_PAGE)?)?;
            let cover = doc.require("meta[property='og:image']")?.attr("content")?;
            let cover = same_site(COVER_PAGE, &cover)?;
            let mut item = work_item(cover.as_str());
            let mut description = [0; 1024];
            item["description"] = json!(localized(
                request,
                "source.description",
                DESCRIPTION,
                &mut description
            )?);
            Ok(json!({"manga": item}))
        }),
    )
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    if args["mangaId"].as_str() != Some(WORK_ID) {
        return Err("invalid_request");
    }
    let groups = if first_batch(args)? {
        load_archive()?
    } else {
        Vec::new()
    };
    let ids: Vec<_> = groups
        .iter()
        .map(|group| format!("{CHAPTER_PREFIX}{}", group.key))
        .collect();
    let chapters: Vec<_> = groups
        .iter()
        .zip(&ids)
        .map(|(group, id)| {
            let mut chapter =
                Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), group.title.as_bytes());
            chapter.language = Some(b"en");
            chapter.page_count = Some(group.pages.len());
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::OldestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let key = args["chapterId"]
                .as_str()
                .and_then(|id| id.strip_prefix(CHAPTER_PREFIX))
                .filter(|key| !key.is_empty())
                .ok_or("invalid_request")?;
            if args.get("mangaId").is_some() && args["mangaId"].as_str() != Some(WORK_ID) {
                return Err("invalid_request");
            }
            let group = load_archive()?
                .into_iter()
                .find(|group| group.key == key)
                .ok_or("not_found")?;
            // These are HTML permalinks. Keeping them in the page table makes entry
            // cost independent of the number of page documents or image requests.
            let pages: Vec<_> = group.pages.iter().enumerate().map(|(index, page)| {
            json!({
                "id": &page.url[url::Position::BeforePath..], "index": index, "title": page.title,
                "image": {"kind": "url", "url": page.url.as_str()},
            })
        }).collect();
            Ok(json!({"pages": pages}))
        }),
    )
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let image = match page_locator(raw) {
                Ok(mut page) => {
                    let selector = page.fragment().map(alloc::string::String::from);
                    page.set_fragment(None);
                    let doc = Node::parse(&port::get(page.as_str())?)?;
                    let image = comic_image(&doc, selector.as_deref())?;
                    same_site(page.as_str(), &image)?
                }
                // Hosts may call the same operation for an already direct cover.
                Err(_) => {
                    let image = same_site(HOME, raw).map_err(|_| "invalid_request")?;
                    if image.fragment().is_some() || !valid_image_path(image.path()) {
                        return Err("invalid_request");
                    }
                    image
                }
            };
            Ok(json!({"url": image.as_str(), "headers": {}}))
        }),
    )
}
