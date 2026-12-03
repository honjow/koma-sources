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
    id: "br.com.mentirinhas.koma",
    name: "Mentirinhas",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "pt-BR",
    description: "Brazilian comic site by Fábio Coala, featuring over 2,360 numbered everyday animal gag strips alongside ongoing story serials like IO and O Monstro in Brazilian Portuguese.",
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
koma_source_sdk::koma_source_exports!("mentirinhas_pt_br", typed_chapters, chapter_failure);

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

const IO_WORK: &str = "manga:io";
const CATEGORIES: &[(&str, &str)] = &[("", "Mentirinhas strips"), ("hq", "HQ"), ("io", "IO")];
const HEADING: &str = ".dmbs-main .post > h2.page-header";
const CARD: &str = ".dmbs-main .post.type-post";
const BODY_IMAGES: &str = ".dmbs-main .post > p img[src], .dmbs-main .post > img[src], .dmbs-main .post .wp-block-image img[src], .dmbs-main .post .gallery img[src]";
const JSON_ACCEPT: &str = "application/json";

struct Reader {
    title: String,
    description: String,
    published: Option<String>,
    pages: Vec<Url>,
}

fn post_url(path: &str) -> Result<Url> {
    if !slug(path) {
        return Err("invalid_request");
    }
    site_url(&format!("/{path}/")).ok_or("invalid_request")
}

fn meta(doc: &Node, key: &str) -> Option<String> {
    doc.one(&format!("meta[property='{key}'][content]"))?
        .attr("content")
        .ok()
}

fn reader(url: &Url) -> Result<Reader> {
    let doc = document(url)?;
    let title = doc.require(HEADING)?.text()?;
    let path = url.path().trim_matches('/');
    let io = numbered(path, "io-");
    let numbered_strip = numbered(path, "mentirinhas-").is_some();
    let description = meta(&doc, "og:description").unwrap_or_default();
    // The same category contains both sequential art and publication updates.
    if io.is_none() && !numbered_strip {
        let classes = doc.require(CARD)?.attr("class")?;
        let is_comic_section = classes
            .split_whitespace()
            .any(|class| matches!(class, "category-mentirinhas" | "category-hq"));
        let prose = doc
            .all(".dmbs-main .post > p")?
            .iter()
            .map(Node::text)
            .collect::<Result<Vec<_>>>()?
            .join(" ");
        if !is_comic_section || promo_post(&title, &format!("{description} {prose}")) {
            return Err("chapter_unavailable");
        }
    }
    // Some legacy posts show a small self-linked promo crop before the
    // full artwork. Follow neither that link nor external sales links.
    let mut teasers = BTreeSet::new();
    for anchor in
        doc.all(".dmbs-main .post > p a[href], .dmbs-main .post .wp-block-image a[href]")?
    {
        let href = anchor.attr("href")?;
        let Some(img) = anchor.one("img[src]") else {
            continue;
        };
        let target = site_url(&href);
        if target
            .as_ref()
            .is_none_or(|target| target.path().trim_matches('/') == path)
        {
            if let Some(image) =
                original(&img.attr("src")?, &img.attr("srcset").unwrap_or_default())
            {
                teasers.insert(image);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for node in doc.all(BODY_IMAGES)? {
        let src = node.attr("src")?;
        let image = original(&src, &node.attr("srcset").unwrap_or_default());
        let Some(image) = image.filter(|image| !promo_image(image) && !teasers.contains(image))
        else {
            continue;
        };
        if let Some(number) = io {
            // The numbered run uses io_NN for the body and io_NN_1 for the promo crop.
            let filename = image.path().rsplit('/').next().unwrap_or_default();
            if !filename.starts_with(&format!("io_{number:02}.")) {
                continue;
            }
        }
        if seen.insert(image.clone()) {
            pages.push(image);
        }
    }
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(Reader {
        title,
        description,
        published: meta(&doc, "article:published_time"),
        pages,
    })
}

struct Entry {
    url: Url,
    title: String,
    cover: Option<Url>,
    date: Option<String>,
}
impl Entry {
    fn item(&self, request: &[u8]) -> Value {
        let slug = self.url.path().trim_matches('/');
        json!({
            "id":format!("manga:{slug}"), "title":self.title, "authors":[AUTHOR],
            "language":LANG, "contentRating":"safe", "cover":cover(request,self.cover.as_ref()),
            "links":[{"kind":"source","url":self.url.as_str()}],
        })
    }
}

fn archive_url(category: &str, search: Option<&str>, page: usize) -> Result<Url> {
    let base = match (category, search) {
        ("", None) => "/c/mentirinhas/",
        ("hq", None) => "/c/hq/",
        ("", Some(_)) => "/",
        _ => return Err("invalid_request"),
    };
    let path = if page == 1 {
        base.into()
    } else {
        format!("{base}page/{page}/")
    };
    let mut url = site_url(&path).ok_or("internal_error")?;
    if let Some(query) = search {
        url.query_pairs_mut().append_pair("s", query);
    }
    Ok(url)
}

fn number_cursor(args: &Value) -> Result<usize> {
    match &args["page"]["cursor"] {
        Value::Null => Ok(1),
        Value::String(s) => s
            .parse::<usize>()
            .ok()
            .filter(|n| *n > 0 && *n < usize::MAX - 2)
            .ok_or("invalid_request"),
        _ => Err("invalid_request"),
    }
}

fn browsed(req: &[u8], category: &str, search: Option<&str>, mut page: usize) -> Result<Value> {
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    let mut next = None;
    // Promotions sometimes occupy a whole provider page. Carry the real
    // provider cursor forward even when no displayed items survive.
    for _ in 0..2 {
        let url = archive_url(category, search, page)?;
        let doc = match document(&url) {
            Err("not_found") if page > 1 => return Ok(port::items(items, None)),
            response => response?,
        };
        doc.require(".dmbs-main")?;
        let expected_next = archive_url(category, search, page + 1)?;
        next = doc
            .all(".dmbs-main .navigation a[href]")?
            .iter()
            .any(|a| {
                a.attr("href")
                    .ok()
                    .and_then(|target| site_url(&target))
                    .as_ref()
                    == Some(&expected_next)
            })
            .then_some(page + 1);
        for card in doc.all(CARD)? {
            let Some(link) = card.one("h2.page-header-category a[rel=bookmark]") else {
                continue;
            };
            let Some(url) = site_url(&link.attr("href")?) else {
                continue;
            };
            let path = url.path().trim_matches('/');
            if !slug(path) || !seen.insert(path.to_string()) {
                continue;
            }
            let title = link.text()?;
            let image = card
                .one(".img-post img[src]")
                .and_then(|img| artwork(&img.attr("src").ok()?));
            if promo_post(&title, "") {
                continue;
            }
            match reader(&url) {
                Ok(reader) => items.push(
                    Entry {
                        url,
                        title,
                        cover: image.or_else(|| reader.pages.into_iter().next()),
                        date: None,
                    }
                    .item(req),
                ),
                Err("not_found" | "chapter_unavailable") => {}
                Err(error) => return Err(error),
            }
        }
        if !items.is_empty() || next.is_none() {
            break;
        }
        page += 1;
    }
    Ok(port::items(items, next))
}

fn io_entries() -> Result<Vec<Entry>> {
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    // The official tag omits some numbered posts including IO-02. The public
    // WordPress index matches the full numbered run without guessing missing URLs.
    for offset in (0..).step_by(100) {
        let mut url = site_url("/wp-json/wp/v2/posts").ok_or("internal_error")?;
        url.query_pairs_mut()
            .append_pair("search", "IO-")
            .append_pair("per_page", "100")
            .append_pair("_fields", "link,title,date_gmt")
            .append_pair("offset", &offset.to_string());
        let raw = port::request(url.as_str(), "GET", headers(JSON_ACCEPT), None)?;
        let rows: Vec<Value> = serde_json::from_str(&raw).map_err(|_| "parse_error")?;
        for row in &rows {
            let Some(url) = row["link"].as_str().and_then(site_url) else {
                continue;
            };
            let path = url.path().trim_matches('/');
            let Some(number) = numbered(path, "io-") else {
                continue;
            };
            let Some(title) = row["title"]["rendered"].as_str() else {
                continue;
            };
            if title != format!("IO-{number:02}") || !seen.insert(number) {
                continue;
            }
            output.push(Entry {
                url,
                title: title.into(),
                cover: None,
                date: row["date_gmt"].as_str().map(|date| format!("{date}Z")),
            });
        }
        if rows.len() < 100 {
            break;
        }
    }
    if output.is_empty() {
        return Err("parse_error");
    }
    Ok(output)
}

fn io_work(req: &[u8], latest: &Entry) -> Result<Value> {
    let url = site_url("/tag/io/").ok_or("internal_error")?;
    let comic = reader(&latest.url)?;
    Ok(
        json!({"id":IO_WORK,"title":"IO","authors":[AUTHOR],"language":LANG,"contentRating":"safe",
        "cover":cover(req,comic.pages.first()),"links":[{"kind":"source","url":url.as_str()}]}),
    )
}

fn run_get_listings(req: &[u8]) -> u32 {
    port::write_result("get_listings", label(req, "listing.comics", "Strips and serials").map(|name| json!({
        "listings":[{"id":"comics","name":name,"supportsPaging":true,"supportsFilters":true}]
    })))
}

fn run_get_filters(req: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        (|| {
            let name = label(req, "filter.category", "Category")?;
            let strips = label(req, "filter.strips", "Mentirinhas strips")?;
            Ok(
                json!({"filters":[port::select("category",&name,"browse",&[("",&strips),("hq","HQ"),("io","IO")])]}),
            )
        })(),
    )
}

fn run_get_manga_list(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(req).and_then(|input| {
            let args = &input["args"];
            if args["listingId"] != "comics" {
                return Err("invalid_request");
            }
            let category = port::filter(args, "category", CATEGORIES)?;
            let cursor = number_cursor(args)?;
            if category != "io" {
                return browsed(req, category, None, cursor);
            }
            if cursor != 1 {
                return Ok(port::items(Vec::new(), None));
            }
            let entries = io_entries()?;
            Ok(port::items(alloc::vec![io_work(req, &entries[0])?], None))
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
            browsed(req, "", Some(query), number_cursor(args)?)
        }),
    )
}

fn work(args: &Value) -> Result<&str> {
    args["mangaId"]
        .as_str()
        .and_then(|id| id.strip_prefix("manga:"))
        .filter(|path| slug(path))
        .ok_or("invalid_request")
}

fn run_get_manga(req: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(req).and_then(|input| {
            let path = work(&input["args"])?;
            if path == "io" {
                let entries = io_entries()?;
                return Ok(json!({"manga":io_work(req,&entries[0])?}));
            }
            let url = post_url(path)?;
            let comic = reader(&url)?;
            let mut item = Entry {
                url,
                title: comic.title,
                cover: comic.pages.into_iter().next(),
                date: comic.published,
            }
            .item(req);
            if !comic.description.is_empty() {
                item["description"] = json!(comic.description);
            }
            Ok(json!({"manga":item}))
        }),
    )
}

fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(req)?;
    let path = work(&input["args"])?;
    let manga_id = input["args"]["mangaId"].as_str().ok_or("invalid_request")?;
    if path == "io" {
        let rows = io_entries()?;
        let ids: Vec<_> = rows
            .iter()
            .map(|row| format!("chapter:{}", row.url.path().trim_matches('/')))
            .collect();
        let chapters: Vec<_> = rows
            .iter()
            .zip(&ids)
            .map(|(row, id)| {
                let mut chapter =
                    Chapter::new(id.as_bytes(), manga_id.as_bytes(), row.title.as_bytes());
                chapter.language = Some(LANG.as_bytes());
                chapter.url = Some(row.url.as_str().as_bytes());
                chapter.chapter_number =
                    numbered(row.url.path().trim_matches('/'), "io-").map(ChapterNumber::Integer);
                chapter.published_at = row.date.as_deref().map(str::as_bytes);
                chapter
            })
            .collect();
        return ChapterResponse::ordered(payload_buf(), req, ChapterOrder::NewestFirst, &chapters)
            .map_err(port::chapter_error);
    }
    let url = post_url(path)?;
    let comic = reader(&url)?;
    let id = format!("chapter:{path}");
    let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), comic.title.as_bytes());
    chapter.language = Some(LANG.as_bytes());
    chapter.url = Some(url.as_str().as_bytes());
    chapter.page_count = Some(comic.pages.len());
    chapter.published_at = comic.published.as_deref().map(str::as_bytes);
    ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error)
}

fn run_get_pages(req: &[u8]) -> u32 {
    port::write_result("get_pages", port::input(req).and_then(|input| {
        let id = input["args"]["chapterId"].as_str().ok_or("invalid_request")?;
        let path = id.strip_prefix("chapter:").ok_or("invalid_request")?;
        let url = post_url(path)?;
        let comic = reader(&url)?;
        Ok(json!({"pages":comic.pages.into_iter().enumerate().map(|(index,image)|port::page(index,id,image)).collect::<Vec<_>>()}))
    }))
}
