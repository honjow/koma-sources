use alloc::{format, string::String, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterOrder, ChapterResponse, ChapterResult},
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
const DESKTOP_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const HTML_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/*,*/*;q=0.8";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.amphibian.koma",
    name: "Amphibian.com",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "en",
    description: "English-language tech workplace comic by Casey Leonard running since 2014, spanning over 820 strips about frogs running a software startup. This source loads official static strip exports; animations and interactive features remain web-only.",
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
    payload: 512 * 1024,
    http_out: 2 * 1024 * 1024,
    body: 1024 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("amphibian_en", typed_chapters, chapter_failure);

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
    let mut scratch = [0; 1024];
    Catalog::from_metadata(METADATA)
        .and_then(|catalog| {
            catalog.text(&Context::from_request(request), key, fallback, &mut scratch)
        })
        .map(String::from)
        .map_err(|_| "internal_error")
}

// The zero-argument export keeps its base text. Opt-in consumers may query
// the same localized catalogue that the packager projects into the manifest.
#[no_mangle]
pub extern "C" fn koma_source_info_localized(ptr: u32, len: u32) -> u32 {
    let Some(req) = read_request(ptr, len) else {
        return write_error("source_info", "invalid_request", "empty request");
    };
    port::write_result("source_info", port::input(req).and_then(|input| {
        let description = match input["args"].get("locale") {
            None => label(req, "source.description", SOURCE_INFO.description)?,
            Some(locale) => {
                let locale = locale.as_str().ok_or("invalid_request")?;
                let metadata: Value = serde_json::from_slice(METADATA).map_err(|_| "internal_error")?;
                metadata["localization"]["messages"]["source.description"]
                    .get(locale).and_then(Value::as_str).unwrap_or(SOURCE_INFO.description).into()
            }
        };
        Ok(json!({"sourceInfo": {
            "id": SOURCE_INFO.id, "name": SOURCE_INFO.name, "version": SOURCE_INFO.version,
            "apiVersion": SOURCE_INFO.api_version, "language": SOURCE_INFO.language,
            "author": SOURCE_INFO.author, "description": description, "contentRating": SOURCE_INFO.content_rating,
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
    let mut image = json!({"kind":"url", "url":url.as_str()});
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
    write_error("get_home", "not_implemented", "")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "not_implemented", "")
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

use alloc::collections::BTreeSet;

struct Episode {
    number: u32,
    title: String,
    date: String,
}

impl Episode {
    fn url(&self) -> Url {
        comic_url(self.number)
    }

    fn item(&self, req: &[u8]) -> Value {
        let page = self.url();
        // The provider's public pins endpoint is canonical for this artwork.
        // get_pages validates the share metadata of the selected episode.
        let image = site_url(&format!("/pins/{}", self.number));
        json!({
            "id":format!("manga:episode:{}",self.number),"title":self.title,"subtitle":self.date,
            "cover":cover(req,image.as_ref()),"authors":[AUTHOR],"language":LANG,"contentRating":"safe",
            "links":[{"kind":"source","url":page.as_str()}],
        })
    }
}

fn comic_url(id: u32) -> Url {
    site_url(&format!("/{id}")).expect("numeric provider path")
}

fn archive(query: Option<&str>) -> Result<Vec<Episode>> {
    let mut url = site_url("/archive").ok_or("internal_error")?;
    if let Some(query) = query {
        url.query_pairs_mut().append_pair("q", query);
    }
    let doc = document(&url)?;
    doc.require(".about-one .about-one-item")?;
    let mut seen = BTreeSet::new();
    let mut episodes = Vec::new();
    for node in doc.all(".about-one .about-one-item > p > a[href]")? {
        let Some(number) = archive_number(&node.attr("href")?) else {
            continue;
        };
        let label = node.text()?;
        let (date, title) = archive_title(&label).ok_or("parse_error")?;
        if seen.insert(number) {
            episodes.push(Episode {
                number,
                title: title.into(),
                date,
            });
        }
    }
    if episodes.is_empty() && query.is_none() {
        return Err("parse_error");
    }
    // The official archive has the reading order, oldest first, even where
    // provider IDs skip. Reverse that verified order for Koma's display.
    episodes.reverse();
    Ok(episodes)
}

fn series(req: &[u8], description: Option<String>) -> Result<Value> {
    let url = site_url("/about").ok_or("internal_error")?;
    let image = site_url("/pins/23");
    let mut item = json!({"id":SERIES,"title":"Amphibian.com","authors":[AUTHOR],"language":LANG,
        "contentRating":"safe","cover":cover(req,image.as_ref()),
        "links":[{"kind":"source","url":url.as_str()}]});
    if let Some(description) = description {
        item["description"] = json!(description);
    }
    Ok(item)
}

fn render_episodes(req: &[u8], args: &Value, episodes: &[Episode]) -> Result<Value> {
    let offset = match &args["page"]["cursor"] {
        Value::Null => 0,
        Value::String(s) => s.parse::<usize>().map_err(|_| "invalid_request")?,
        _ => return Err("invalid_request"),
    };
    let limit = args["page"]["limit"].as_u64().unwrap_or(20).clamp(1, 50) as usize;
    let items: Vec<_> = episodes
        .iter()
        .skip(offset)
        .take(limit)
        .map(|episode| episode.item(req))
        .collect();
    let next = offset + items.len();
    Ok(port::items(items, (next < episodes.len()).then_some(next)))
}

fn run_get_listings(req: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        (|| {
            Ok(json!({"listings":[
                {"id":"series","name":SOURCE_INFO.name,"supportsPaging":false,"supportsFilters":false},
                {"id":"archive","name":label(req,"listing.archive","Comic archive")?,"supportsPaging":true,"supportsFilters":true}
            ]}))
        })(),
    )
}

fn run_get_filters(req: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        (|| {
            let label_year = label(req, "filter.year", "Year")?;
            let all = label(req, "filter.all", "All years")?;
            let episodes = archive(None)?;
            let years: BTreeSet<_> = episodes.iter().map(|episode| &episode.date[..4]).collect();
            let mut opts = alloc::vec![("", all.as_str())];
            opts.extend(years.into_iter().rev().map(|year| (year, year)));
            Ok(json!({"filters":[port::select("year",&label_year,"browse",&opts)]}))
        })(),
    )
}

fn run_get_manga_list(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(req).and_then(|input| {
            let args = &input["args"];
            match args["listingId"].as_str() {
                Some("series") => Ok(port::items(alloc::vec![series(req, None)?], None)),
                Some("archive") => {
                    let year = match &args["filters"]["year"] {
                        Value::Null => "",
                        Value::String(s)
                            if s.is_empty()
                                || (s.len() == 4
                                    && s.bytes().all(|digit| digit.is_ascii_digit())) =>
                        {
                            s
                        }
                        _ => return Err("invalid_request"),
                    };
                    let mut episodes = archive(None)?;
                    episodes.retain(|episode| episode.date.starts_with(year));
                    render_episodes(req, args, &episodes)
                }
                _ => Err("invalid_request"),
            }
        }),
    )
}

fn run_search(req: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(req).and_then(|input| {
            let args = &input["args"];
            let query = args["query"].as_str().ok_or("invalid_request")?.trim();
            if query.is_empty() {
                return Ok(port::items(Vec::new(), None));
            }
            render_episodes(req, args, &archive(Some(query))?)
        }),
    )
}

fn lookup_episode(manga_id: &str) -> Result<Episode> {
    let number = manga_id
        .strip_prefix("manga:episode:")
        .and_then(number)
        .ok_or("invalid_request")?;
    archive(None)?
        .into_iter()
        .find(|episode| episode.number == number)
        .ok_or("not_found")
}

fn run_get_manga(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(req).and_then(|input| {
            let manga_id = input["args"]["mangaId"].as_str().ok_or("invalid_request")?;
            let manga = if manga_id == SERIES {
                let url = site_url("/about").ok_or("internal_error")?;
                let doc = document(&url)?;
                let description = doc.require(".about-one .about-one-content > p")?.text()?;
                series(req, Some(description))?
            } else {
                lookup_episode(manga_id)?.item(req)
            };
            Ok(json!({"manga":manga}))
        }),
    )
}

fn create_chapter<'a>(
    row: &'a Episode,
    id: &'a String,
    manga_id: &'a str,
    url: &'a Url,
) -> Chapter<'a> {
    let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), row.title.as_bytes());
    chapter.language = Some(LANG.as_bytes());
    chapter.published_at = Some(row.date.as_bytes());
    chapter.url = Some(url.as_str().as_bytes());
    chapter.page_count = Some(1);
    chapter
}

fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(req)?;
    let manga_id = input["args"]["mangaId"].as_str().ok_or("invalid_request")?;
    if manga_id != SERIES {
        let row = lookup_episode(manga_id)?;
        let id = format!("chapter:{}", row.number);
        return ChapterResponse::single(
            payload_buf(),
            create_chapter(&row, &id, manga_id, &row.url()),
        )
        .map_err(port::chapter_error);
    }
    let rows = archive(None)?;
    let ids: Vec<_> = rows
        .iter()
        .map(|row| format!("chapter:{}", row.number))
        .collect();
    let urls: Vec<_> = rows.iter().map(Episode::url).collect();
    let chapters: Vec<_> = rows
        .iter()
        .zip(&ids)
        .zip(&urls)
        .map(|((row, id), url)| create_chapter(row, id, manga_id, url))
        .collect();
    ChapterResponse::ordered(payload_buf(), req, ChapterOrder::NewestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn run_get_pages(req: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(req).and_then(|input| {
            let id = input["args"]["chapterId"]
                .as_str()
                .ok_or("invalid_request")?;
            let number = id
                .strip_prefix("chapter:")
                .and_then(number)
                .ok_or("invalid_request")?;
            let doc = document(&comic_url(number))?;
            let share = doc
                .require("a[href*='pinterest.com/pin/create/button/']")?
                .attr("href")?;
            let image = official_pin(&share, number).ok_or("chapter_unavailable")?;
            Ok(json!({"pages":[port::page(0,id,image)]}))
        }),
    )
}
