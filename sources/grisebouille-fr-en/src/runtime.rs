use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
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
    id: "net.grisebouille.koma",
    name: "Grise Bouille",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "all",
    description: "French-English webcomic blog updated by Gee (Simon Giraudot) since 2015, collecting over 440 CC BY-SA strips across French series and English editions (such as Tu sais quoi ?, Cases noisette, and Frying Panels) on math puzzles, science, Greek myths, and politics.",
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
koma_source_sdk::koma_source_exports!("grisebouille_fr_en", typed_chapters, chapter_failure);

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
use koma_source_sdk::chapters::ChapterNumber;

const LANGUAGE_OPTIONS: &[(&str, &str)] = &[
    ("", "French and English"),
    ("fr", "French"),
    ("en", "English"),
];
const EPISODES: &str = "main .episodes > a[href]";

struct Entry {
    url: Url,
    title: String,
    date: String,
    episode: String,
    image: Option<Url>,
}
impl Entry {
    fn item(&self, request: &[u8], kind: &str) -> Value {
        let path = self.url.path().trim_matches('/');
        json!({
            "id":format!("manga:{kind}:{path}"), "title":self.title,
            "language":language(path), "authors":[AUTHOR], "contentRating":"safe",
            "cover":cover(request, self.image.as_ref()),
            "links":[{"kind":"source","url":self.url.as_str()}],
        })
    }
}

fn resolve_series(path: &str) -> Result<(Url, String)> {
    let key = series_key(path).ok_or("invalid_request")?;
    let url = site_url(&format!("/{path}/")).ok_or("invalid_request")?;
    if url.path().trim_matches('/') != path || url.query().is_some() {
        return Err("invalid_request");
    }
    Ok((url, key))
}

fn text(node: &Node, selector: &str) -> Result<String> {
    node.require(selector)?.text()
}

fn series_index(lang: &str) -> Result<Vec<Entry>> {
    let url = site_url(if lang == "en" {
        "/en/series/"
    } else {
        "/series/"
    })
    .ok_or("internal_error")?;
    let doc = document(&url)?;
    doc.require("main .series-index-item")?;
    let mut items = Vec::new();
    for node in doc.all("main .series-index-item a.series-link[href]")? {
        let Some(url) = site_url(&node.attr("href")?) else {
            continue;
        };
        if series_key(url.path()).is_none() {
            continue;
        }
        let logo = node.require("img[alt][src]")?;
        items.push(Entry {
            url,
            title: logo.attr("alt")?,
            date: String::new(),
            episode: String::new(),
            image: artwork(&logo.attr("src")?),
        });
    }
    Ok(items)
}

fn episodes(doc: &Node, lang: &str, from_archive: bool) -> Result<Vec<Entry>> {
    doc.require("main .episodes")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for node in doc.all(EPISODES)? {
        let Some(url) = article(&node.attr("href")?) else {
            continue;
        };
        if language(url.path()) != lang {
            continue;
        }
        let image = if from_archive {
            let Some(logo) = archive_cover(&url, &node.attr("class")?) else {
                continue;
            };
            Some(logo)
        } else {
            if series_intro(url.path()) {
                continue;
            }
            None
        };
        if !seen.insert(url.path().trim_end_matches('/').to_string()) {
            continue;
        }
        let title = text(&node, ".episode-name")?;
        if title.is_empty() {
            continue;
        }
        let number = text(&node, ".episode-nb")?;
        let episode = number
            .rsplit_once('(')
            .and_then(|(_, n)| n.strip_suffix(')'))
            .unwrap_or_default()
            .into();
        items.push(Entry {
            url,
            title,
            date: text(&node, ".episode-date")?,
            episode,
            image,
        });
    }
    Ok(items)
}

fn archive(lang: &str) -> Result<Vec<Entry>> {
    let url =
        site_url(if lang == "en" { "/en/tout/" } else { "/tout/" }).ok_or("internal_error")?;
    episodes(&document(&url)?, lang, true)
}

fn reader(url: &Url) -> Result<(String, Vec<Url>)> {
    let doc = document(url)?;
    let title = text(&doc, "main .main > h1")?;
    let selector = if legacy_episode(url.path()) {
        "main .main > p img[src], main .main > img[src], main .main .BD img[src]"
    } else {
        "main .main .BD img[src], main .main .lcm-image img[src]"
    };
    let mut seen = BTreeSet::new();
    let pages: Vec<_> = doc
        .all(selector)?
        .iter()
        .filter_map(|node| {
            let raw = node.attr("src").ok()?;
            episode_image(url, &raw).filter(|image| seen.insert(image.clone()))
        })
        .collect();
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok((title, pages))
}

fn selection(args: &Value) -> Result<&[&'static str]> {
    match port::filter(args, "language", LANGUAGE_OPTIONS)? {
        "fr" => Ok(&["fr"]),
        "en" => Ok(&["en"]),
        _ => Ok(&["fr", "en"]),
    }
}

fn offset(args: &Value) -> Result<usize> {
    match &args["page"]["cursor"] {
        Value::Null => Ok(0),
        Value::String(s) => s.parse().map_err(|_| "invalid_request"),
        _ => Err("invalid_request"),
    }
}

fn collect_archive(req: &[u8], args: &Value, query: Option<&str>) -> Result<Value> {
    let query = query.map(fold);
    if query.as_deref() == Some("") {
        return Ok(port::items(Vec::new(), None));
    }
    let position = offset(args)?;
    let limit = args["page"]["limit"].as_u64().unwrap_or(8).clamp(1, 8) as usize;
    // Each selected edition costs one index request. The index class and the
    // audited exclusions supply catalogue covers without fetching post bodies.
    let mut entries = Vec::new();
    for lang in selection(args)? {
        entries.extend(archive(lang)?);
    }
    // Stable merge: dates are ISO strings and each site edition already provides its own order.
    entries.sort_by(|a, b| b.date.cmp(&a.date));
    if let Some(query) = query {
        entries.retain(|entry| fold(&entry.title).contains(&query));
    }
    let items: Vec<_> = entries
        .iter()
        .skip(position)
        .take(limit)
        .map(|entry| entry.item(req, "post"))
        .collect();
    let next = position + items.len();
    Ok(port::items(items, (next < entries.len()).then_some(next)))
}

fn run_get_listings(req: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        (|| {
            Ok(json!({"listings":[
                {"id":"series","name":label(req,"listing.series","Comic series")?,"supportsPaging":false,"supportsFilters":true},
                {"id":"archive","name":label(req,"listing.archive","Comic archive")?,"supportsPaging":true,"supportsFilters":true}
            ]}))
        })(),
    )
}

fn run_get_filters(req: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        (|| {
            let all = label(req, "filter.all", "French and English")?;
            let fr = label(req, "filter.fr", "French")?;
            let en = label(req, "filter.en", "English")?;
            let name = label(req, "filter.language", "Comic language")?;
            Ok(
                json!({"filters":[port::select("language",&name,"both",&[("",&all),("fr",&fr),("en",&en)])]}),
            )
        })(),
    )
}

fn run_get_manga_list(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(req).and_then(|input| {
            let args = &input["args"];
            match args["listingId"].as_str() {
                Some("archive") => collect_archive(req, args, None),
                Some("series") => {
                    let mut items = Vec::new();
                    for lang in selection(args)? {
                        items.extend(
                            series_index(lang)?
                                .iter()
                                .map(|entry| entry.item(req, "series")),
                        );
                    }
                    Ok(port::items(items, None))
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
            collect_archive(
                req,
                args,
                Some(args["query"].as_str().ok_or("invalid_request")?),
            )
        }),
    )
}

fn work_id(args: &Value) -> Result<(&str, &str, &str)> {
    let id = args["mangaId"].as_str().ok_or("invalid_request")?;
    let (kind, path) = id
        .strip_prefix("manga:")
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    Ok((id, kind, path))
}

fn run_get_manga(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(req).and_then(|input| {
            let (_, kind, path) = work_id(&input["args"])?;
            let (entry, description) = match kind {
                "series" => {
                    let (url, _) = resolve_series(path)?;
                    let doc = document(&url)?;
                    let logo = doc.require("main .series-link img")?;
                    let entry = Entry {
                        url,
                        title: logo.attr("alt")?,
                        date: String::new(),
                        episode: String::new(),
                        image: artwork(&logo.attr("src")?),
                    };
                    (entry, text(&doc, "main .main > p")?)
                }
                "post" if slug(path) => {
                    let url = article(&format!("/{path}")).ok_or("invalid_request")?;
                    let (title, images) = reader(&url)?;
                    (
                        Entry {
                            url,
                            title,
                            date: String::new(),
                            episode: String::new(),
                            image: images.into_iter().next(),
                        },
                        String::new(),
                    )
                }
                _ => return Err("invalid_request"),
            };
            let mut item = entry.item(req, kind);
            if !description.is_empty() {
                item["description"] = json!(description);
            }
            Ok(json!({"manga":item}))
        }),
    )
}

fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(req)?;
    let (id, kind, path) = work_id(&input["args"])?;
    if kind == "post" && slug(path) {
        let url = article(&format!("/{path}")).ok_or("invalid_request")?;
        let (title, images) = reader(&url)?;
        let chapter_id = format!("chapter:{path}");
        let mut chapter = Chapter::new(chapter_id.as_bytes(), id.as_bytes(), title.as_bytes());
        chapter.language = Some(language(path).as_bytes());
        chapter.url = Some(url.as_str().as_bytes());
        chapter.page_count = Some(images.len());
        return ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error);
    }
    if kind != "series" {
        return Err("invalid_request");
    }
    let (url, key) = resolve_series(path)?;
    let lang = language(&key);
    let rows = episodes(&document(&url)?, lang, false)?;
    let ids: Vec<_> = rows
        .iter()
        .map(|row| format!("chapter:{}", row.url.path().trim_matches('/')))
        .collect();
    let chapters: Vec<_> = rows
        .iter()
        .zip(&ids)
        .map(|(row, chapter_id)| {
            let mut chapter =
                Chapter::new(chapter_id.as_bytes(), id.as_bytes(), row.title.as_bytes());
            chapter.url = Some(row.url.as_str().as_bytes());
            chapter.language = Some(lang.as_bytes());
            chapter.published_at = Some(row.date.as_bytes());
            chapter.chapter_number = row.episode.parse().ok().map(ChapterNumber::Integer);
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), req, ChapterOrder::NewestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn run_get_pages(req: &[u8]) -> u32 {
    port::write_result("get_pages", port::input(req).and_then(|input| {
        let id = input["args"]["chapterId"].as_str().ok_or("invalid_request")?;
        let slug = id.strip_prefix("chapter:").filter(|path| slug(path)).ok_or("invalid_request")?;
        let url = article(&format!("/{slug}")).ok_or("invalid_request")?;
        let (_, pages) = reader(&url)?;
        Ok(json!({"pages":pages.into_iter().enumerate().map(|(index,image)|port::page(index,id,image)).collect::<Vec<_>>()}))
    }))
}
