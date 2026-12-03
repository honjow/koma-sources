use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterResponse, ChapterResult},
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use serde_json::{json, Value};
use url::Url;

use super::provider::*;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::{Node, Result};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANGUAGE: &str = "es";
const DESKTOP_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const HTML_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/*,*/*;q=0.8";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.elsistemad13.es.koma",
    name: "El Sistema D13",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: LANGUAGE,
    description: "Joan Tretze has drawn himself into this Spanish comic strip since 2009. Tabletop role-playing, life online and relationships fuel the jokes, and the characters sometimes realize they are in a comic.",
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
    filters: true,
    settings: false,
    home: false,
    credentials: false,
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 832 * 1024,
    http_out: 1024 * 1024,
    body: 768 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("elsistemad13_es", typed_chapters, chapter_failure);

fn headers(accept: &str) -> Value {
    json!({"User-Agent": DESKTOP_AGENT, "Accept": accept, "Referer": SITE})
}

fn document(url: &Url) -> Result<Node> {
    Node::parse(&port::request(
        url.as_str(),
        "GET",
        headers(HTML_ACCEPT),
        None,
    )?)
}

fn label(request: &[u8], key: &str, fallback: &str) -> Result<String> {
    let mut buffer = [0; 1024];
    Catalog::from_metadata(METADATA)
        .and_then(|catalog| {
            catalog.text(&Context::from_request(request), key, fallback, &mut buffer)
        })
        .map(String::from)
        .map_err(|_| "internal_error")
}

// The production ABI calls the original zero-argument export. A caller with
// a request envelope can opt into localized source_info using this export.
#[no_mangle]
pub extern "C" fn koma_source_info_localized(ptr: u32, len: u32) -> u32 {
    let Some(request) = read_request(ptr, len) else {
        return write_error("source_info", "invalid_request", "empty request");
    };
    port::write_result("source_info", port::input(request).and_then(|input| {
        let description = match input["args"].get("locale") {
            None => label(request, "source.description", SOURCE_INFO.description)?,
            Some(locale) => {
                let locale = locale.as_str().ok_or("invalid_request")?;
                let metadata: Value = serde_json::from_slice(METADATA).map_err(|_| "internal_error")?;
                metadata["localization"]["messages"]["source.description"]
                    .get(locale).and_then(Value::as_str).unwrap_or(SOURCE_INFO.description).into()
            }
        };
        Ok(json!({"sourceInfo": {
            "id": SOURCE_INFO.id, "name": SOURCE_INFO.name, "version": SOURCE_INFO.version,
            "apiVersion": SOURCE_INFO.api_version, "language": LANGUAGE, "author": SOURCE_INFO.author,
            "description": description, "contentRating": SOURCE_INFO.content_rating,
        }, "capabilities": {
            "search": SOURCE_CAPS.search, "mangaDetail": SOURCE_CAPS.manga_detail,
            "chapters": SOURCE_CAPS.chapters, "pages": SOURCE_CAPS.pages,
            "listings": SOURCE_CAPS.listings, "mangaList": SOURCE_CAPS.manga_list,
            "filters": SOURCE_CAPS.filters, "settings": SOURCE_CAPS.settings, "home": SOURCE_CAPS.home,
            "imageRequest": SOURCE_CAPS.image_request,
            "future": {"process_page_image":false,"page_description":false,"base_url":false,
                "login":false,"auth":false,"deeplink":false,"migration":false},
        }}))
    }))
}

fn cover(request: &[u8], url: Option<&Url>) -> Value {
    let Some(url) = url else {
        return json!({"kind":"none"});
    };
    let mut image = json!({"kind":"url","url":url.as_str()});
    if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
        image["headers"] = headers(IMAGE_ACCEPT);
    }
    image
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = artwork(raw).ok_or("invalid_request")?;
            Ok(json!({"url":url.as_str(),"headers":headers(IMAGE_ACCEPT)}))
        }),
    )
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated source home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

use koma_source_sdk::{chapters::ChapterOrder, host};

const WORK_ID: &str = "manga:el-sistema-d13";
const CHAPTER_PREFIX: &str = "chapter:el-sistema-d13:";
const ARCHIVE_PATH: &str = "category/comic/";
const COVER: &str = "https://www.elsistemad13.com/comics/2009-12-10-Tira001.jpg";

fn site_route(path: &str) -> Result<Url> {
    Url::parse(SITE)
        .and_then(|base| base.join(path))
        .map_err(|_| "internal_error")
}

fn work_item(request: &[u8]) -> Value {
    json!({
        "id":WORK_ID, "title":SOURCE_INFO.name, "language":LANGUAGE,
        "authors":["Joan Tretze"], "artists":["Joan Tretze"], "status":"ongoing",
        "contentRating":"safe", "cover":cover(request, artwork(COVER).as_ref()),
        "links":[{"kind":"source","url":format!("{SITE}somos/")}],
    })
}

fn require_work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK_ID))
        .then_some(())
        .ok_or("invalid_request")
}

fn year(text: &str) -> Result<u16> {
    text.split_whitespace()
        .last()
        .and_then(|year| year.parse().ok())
        .ok_or("parse_error")
}

fn archive_page(page: usize) -> Result<(Vec<Entry>, bool)> {
    let path = if page == 1 {
        ARCHIVE_PATH.to_string()
    } else {
        format!("{ARCHIVE_PATH}page/{page}/")
    };
    let doc = document(&site_route(&path)?)?;
    let table = doc.require("table.archive-table")?;
    let mut entries = Vec::new();
    for row in table.all("tr")? {
        let link = row.require(".archive-title a[href]")?;
        if let Some(url) = comic_url(&link.attr("href")?) {
            let title = link.text()?;
            let year = year(&row.require(".archive-date")?.text()?)?;
            entries.push((entry_slug(&url).ok_or("parse_error")?.into(), title, year));
        }
    }
    let next = site_route(&format!("{ARCHIVE_PATH}page/{}/", page + 1))?;
    let has_more = doc.all("#paginav a[href]")?.iter().any(|a| {
        a.attr("href")
            .ok()
            .and_then(|s| site_route(&s).ok())
            .is_some_and(|mut url| {
                let _ = url.set_scheme("https");
                url == next
            })
    });
    Ok((entries, has_more))
}

fn archive() -> Result<Vec<Entry>> {
    let archived = snapshot()?;
    let mut live = Vec::new();
    // Koma reads every chapter cursor before opening details. Join the live
    // archive head here and emit one complete catalog, keeping the old tail
    // in-package. If the package is old enough to lose the nearby anchor,
    // surface a catalog error instead of offering a truncated history.
    for page in 1..=6 {
        let (entries, has_more) = archive_page(page)?;
        let has_anchor = entries
            .iter()
            .any(|entry| archived.iter().any(|old| old.0 == entry.0));
        live.extend(entries);
        if has_anchor {
            return merge(archived, live).ok_or("parse_error");
        }
        if !has_more {
            break;
        }
    }
    Err("parse_error")
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let name = label(request, "listing.comics", "Series")?;
        Ok(json!({"listings":[{"id":"comics","name":name,"supportsPaging":false,"supportsFilters":true}]}))
    }))
}

fn run_get_filters(request: &[u8]) -> u32 {
    port::write_result("get_filters", port::input(request).and_then(|_| {
        let entries = snapshot()?;
        let label_year = label(request, "filter.year", "Year")?;
        let label_all = label(request, "filter.all", "All years")?;
        let years: alloc::collections::BTreeSet<_> = entries.iter().map(|entry| entry.2).collect();
        let mut options = vec![json!({"value":"","label":label_all})];
        options.extend(years.iter().rev().map(|year| {
            let value = year.to_string();
            json!({"value":value,"label":value})
        }));
        Ok(json!({
            "filters":[{"type":"select","id":"year","name":label_year,"scope":"browse","default":"","options":options}],
            "useSearchForFilters":false
        }))
    }))
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("comics") {
                return Err("invalid_request");
            }
            if !args["page"]["cursor"].is_null() {
                return Ok(port::items(Vec::new(), None));
            }
            let mut item = work_item(request);
            match args["filters"].get("year") {
                None => {}
                Some(Value::String(year)) if year.is_empty() => {}
                Some(Value::String(year)) => {
                    let year = year.parse::<u16>().map_err(|_| "invalid_request")?;
                    let catalog = snapshot()?;
                    let Some(entry) = catalog.iter().find(|entry| entry.2 == year) else {
                        return Ok(port::items(Vec::new(), None));
                    };
                    // A year narrows the archive preview. The serial's work ID
                    // remains the same so library progress spans all years.
                    item["subtitle"] = json!(format!("{} · {}", year, entry.1));
                }
                _ => return Err("invalid_request"),
            }
            Ok(port::items(vec![item], None))
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if !args["page"]["cursor"].is_null() {
                return Ok(port::items(Vec::new(), None));
            }
            let query = args["query"].as_str().unwrap_or("").trim();
            let mut item = work_item(request);
            if !SOURCE_INFO
                .name
                .to_lowercase()
                .contains(&query.to_lowercase())
                && !"joan tretze".contains(&query.to_lowercase())
            {
                let mut url = site_route("")?;
                url.query_pairs_mut().append_pair("s", query);
                let doc = document(&url)?;
                let mut matched = None;
                for link in doc.all("#content h2.post-title a[href]")? {
                    if comic_url(&link.attr("href")?).is_some() {
                        let title = link.text()?;
                        if matched.is_none() || title.to_lowercase().contains(&query.to_lowercase())
                        {
                            matched = Some(title);
                        }
                        if matched
                            .as_ref()
                            .is_some_and(|text| text.to_lowercase().contains(&query.to_lowercase()))
                        {
                            break;
                        }
                    }
                }
                if matched.is_none() {
                    // The local archive covers titles beyond the first mixed
                    // WordPress search page, including the earliest strips.
                    matched = snapshot()?
                        .into_iter()
                        .find(|entry| entry.1.to_lowercase().contains(&query.to_lowercase()))
                        .map(|entry| entry.1);
                }
                let Some(title) = matched else {
                    return Ok(port::items(Vec::new(), None));
                };
                item["subtitle"] = json!(title);
            }
            Ok(port::items(vec![item], None))
        }),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            require_work(&input["args"])?;
            let mut manga = work_item(request);
            manga["description"] = json!(label(
                request,
                "source.description",
                SOURCE_INFO.description
            )?);
            Ok(json!({"manga":manga}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    require_work(&port::input(request)?["args"])?;
    let entries = archive()?;
    let keys: Vec<_> = entries
        .iter()
        .map(|entry| format!("{CHAPTER_PREFIX}{}", entry.0))
        .collect();
    let urls: Vec<_> = entries
        .iter()
        .map(|entry| chapter_url(&entry.0).ok_or("parse_error"))
        .collect::<Result<_>>()?;
    let mut chapters = Vec::with_capacity(entries.len());
    for ((entry, key), url) in entries.iter().zip(&keys).zip(&urls) {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let mut chapter = Chapter::new(key.as_bytes(), WORK_ID.as_bytes(), entry.1.as_bytes());
        chapter.url = Some(url.as_str().as_bytes());
        chapter.language = Some(LANGUAGE.as_bytes());
        chapters.push(chapter);
    }
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::NewestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args.get("mangaId").is_some() {
                require_work(args)?;
            }
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let slug = id
                .strip_prefix(CHAPTER_PREFIX)
                .filter(|slug| !slug.is_empty() && !slug.contains(['/', '?', '#']))
                .ok_or("invalid_request")?;
            let url = chapter_url(slug).ok_or("invalid_request")?;
            let doc = document(&url)?;
            let mut pages = Vec::new();
            for image in doc.all(IMAGE_NODES)? {
                if let Some(url) = artwork(&image.attr("src")?) {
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
