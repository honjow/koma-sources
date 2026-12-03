use alloc::{format, string::String, vec::Vec};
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
const LANGUAGE: &str = "de";
const DESKTOP_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const HTML_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/*,*/*;q=0.8";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "de.islieb.koma",
    name: "islieb",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: LANGUAGE,
    description: "German minimalist stick-figure comic blog islieb by Eylou, presenting short strips about love, social life, and everyday absurdities alongside recurring alpacas, cats, and cookies.",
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
    payload: 128 * 1024,
    http_out: 1024 * 1024,
    body: 768 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("islieb_de", typed_chapters, chapter_failure);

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

const CATEGORIES: &[(&str, &str)] = &[
    ("", ""),
    ("storys", "Storys"),
    ("comics", "Comics"),
    ("comics2", "Comics 2"),
];

struct Comic {
    url: Url,
    title: String,
    images: Vec<Url>,
}

impl Comic {
    fn slug(&self) -> &str {
        self.url.path().trim_matches('/')
    }

    fn item(&self, request: &[u8]) -> Value {
        json!({
            "id": format!("manga:{}", self.slug()), "title": self.title, "language": LANGUAGE,
            "authors": ["Eylou"], "artists": ["Eylou"], "contentRating": "safe",
            "cover": cover(request, self.images.first()),
            "links": [{"kind":"source","url":self.url.as_str()}],
        })
    }
}

fn image_url(node: &Node) -> Option<Url> {
    ["data-src", "src"]
        .into_iter()
        .find_map(|key| artwork(&node.attr(key).ok()?))
}

fn comic(article: &Node, fallback: Option<&Url>) -> Result<Option<Comic>> {
    if article.one("form.post-password-form").is_some() {
        return Ok(None);
    }
    let heading = article.require(".entry-title")?;
    let url = heading
        .one("a[href]")
        .and_then(|a| a.attr("href").ok())
        .and_then(|href| post_url(&href))
        .or_else(|| fallback.cloned());
    let Some(url) = url else {
        return Ok(None);
    };
    let Some(body) = article.one(BODY) else {
        return Ok(None);
    };
    let promo: Vec<_> = body
        .all(PROMO_NODES)?
        .iter()
        .filter_map(image_url)
        .collect();
    let mut images = Vec::new();
    let images_scope = if body.one(".comic-post img").is_some() {
        COMIC_IMAGES
    } else {
        IMAGE_NODES
    };
    for node in body.all(images_scope)? {
        let dimension = |name| node.attr_bounded(name, 16).ok()?.parse().ok();
        if usable_size(dimension("width"), dimension("height")) {
            if let Some(url) = image_url(&node) {
                if !promo.contains(&url) && !images.contains(&url) {
                    images.push(url);
                }
            }
        }
    }
    let title = heading.text()?;
    Ok((!title.is_empty() && !images.is_empty()).then_some(Comic { url, title, images }))
}

fn route(category: &str, query: &str, page: usize) -> Result<Url> {
    let mut url = Url::parse(SITE).map_err(|_| "internal_error")?;
    let mut path = if category.is_empty() {
        "/".into()
    } else {
        format!("/zeige/{category}/")
    };
    if page > 1 {
        path.push_str(&format!("page/{page}/"));
    }
    url.set_path(&path);
    if !query.is_empty() {
        url.query_pairs_mut().append_pair("s", query);
    }
    Ok(url)
}

fn catalogue(request: &[u8], args: &Value, category: &str, query: &str) -> Result<Value> {
    let page = match &args["page"]["cursor"] {
        Value::Null => 1,
        Value::String(value) => value
            .parse::<usize>()
            .ok()
            .filter(|v| *v > 1)
            .ok_or("invalid_request")?,
        _ => return Err("invalid_request"),
    };
    let url = route(category, query, page)?;
    let doc = document(&url)?;
    if doc.one("main.content").is_none() {
        return Err("parse_error");
    }
    let mut items = Vec::new();
    for article in doc.all(POSTS)? {
        if let Some(comic) = comic(&article, None)? {
            items.push(comic.item(request));
        }
    }
    let next = page.checked_add(1).ok_or("invalid_request")?;
    let next_url = route(category, query, next)?;
    let has_next = doc
        .one(".archive-pagination .pagination-next a[href]")
        .and_then(|node| node.attr("href").ok())
        .and_then(|url| Url::parse(&url).ok())
        .is_some_and(|url| {
            url.path() == next_url.path() && url.query_pairs().eq(next_url.query_pairs())
        });
    Ok(port::items(items, has_next.then_some(next)))
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let name = label(request, "listing.latest", "Latest comics")?;
        Ok(json!({"listings":[{"id":"latest","name":name,"supportsPaging":true,"supportsFilters":true}]}))
    }))
}

fn run_get_filters(request: &[u8]) -> u32 {
    port::write_result("get_filters", port::input(request).and_then(|_| {
        let category = label(request, "filter.category", "Category")?;
        let latest = label(request, "filter.latest", "Latest")?;
        let preferred = [("", latest.as_str()), CATEGORIES[1], CATEGORIES[2], CATEGORIES[3]];
        Ok(json!({"filters":[port::select("category", &category, "browse", &preferred)],"useSearchForFilters":false}))
    }))
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("latest") {
                return Err("invalid_request");
            }
            catalogue(
                request,
                args,
                port::filter(args, "category", CATEGORIES)?,
                "",
            )
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            catalogue(
                request,
                args,
                "",
                args["query"].as_str().unwrap_or("").trim(),
            )
        }),
    )
}

fn story(args: &Value, key: &str, prefix: &str) -> Result<Comic> {
    let slug = args[key]
        .as_str()
        .and_then(|id| id.strip_prefix(prefix))
        .filter(|slug| !slug.is_empty() && !slug.contains(['/', '?', '#']))
        .ok_or("invalid_request")?;
    let url = post_url(&format!("{SITE}{slug}/")).ok_or("invalid_request")?;
    let doc = document(&url)?;
    let canonical = doc
        .one("link[rel=canonical][href]")
        .and_then(|node| node.attr("href").ok())
        .and_then(|href| post_url(&href));
    if canonical.as_ref() != Some(&url) {
        return Err("chapter_unavailable");
    }
    let article = doc.one(POSTS).ok_or("chapter_unavailable")?;
    comic(&article, Some(&url))?.ok_or("chapter_unavailable")
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            Ok(json!({"manga":story(&input["args"], "mangaId", "manga:")?.item(request)}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let work = story(&input["args"], "mangaId", "manga:")?;
    let id = format!("chapter:{}", work.slug());
    let manga_id = format!("manga:{}", work.slug());
    let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), work.title.as_bytes());
    chapter.url = Some(work.url.as_str().as_bytes());
    chapter.language = Some(LANGUAGE.as_bytes());
    chapter.page_count = Some(work.images.len());
    ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let work = story(args, "chapterId", "chapter:")?;
            let chapter = args["chapterId"].as_str().ok_or("invalid_request")?;
            let pages: Vec<_> = work
                .images
                .into_iter()
                .enumerate()
                .map(|(i, url)| port::page(i, chapter, url))
                .collect();
            Ok(json!({"pages":pages}))
        }),
    )
}
