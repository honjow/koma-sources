use alloc::{
    format,
    string::{String, ToString},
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
const LANGUAGE: &str = "fr";
const DESKTOP_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const HTML_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/*,*/*;q=0.8";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "org.citytoon.fr.koma",
    name: "Citytoon",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: LANGUAGE,
    description: "French documentary webtoon library by Citytoon presenting vertical-scroll comics on historical sites in Nouvelle-Aquitaine—such as Charroux Abbey and the siege of La Rochelle—alongside profiles of athletes and sporting events.",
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
koma_source_sdk::koma_source_exports!("citytoon_fr", typed_chapters, chapter_failure);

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

use alloc::collections::BTreeSet;
use koma_source_sdk::chapters::ChapterOrder;

const AVAILABILITY: &str = include_str!("../assets/reader-audit-2026-12-03.json");
const CATEGORIES: &[(&str, &str)] = &[
    ("", ""),
    ("patrimoine", "Patrimoine"),
    ("sport", "Sport"),
    ("series", "Séries"),
];
// The official archive grid omits this public comic when its thumbnail is
// missing. Keep its placement fixed at the end of the complete archive.
const WITHOUT_ARCHIVE_THUMBNAIL: &str = "/comic/webtoonbtob/";
const PROTECTED_CARD: &str = ".post-password-required, .post-password-form";
const REFUSED: &str = "chapter_unavailable";

struct Work {
    id: String,
    title: String,
    url: Url,
    cover: Option<Url>,
}

impl Work {
    fn item(&self, request: &[u8]) -> Value {
        json!({
            "id":self.id, "title":self.title, "language":LANGUAGE, "contentRating":"safe",
            "cover":cover(request,self.cover.as_ref()),
            "links":[{"kind":"source","url":self.url.as_str()}],
        })
    }
}

struct ReaderEntry {
    url: Url,
    title: String,
    cover: Option<Url>,
    pages: Vec<Url>,
}

fn meta(doc: &Node, field: &str) -> Option<String> {
    doc.one(&format!("meta[property='og:{field}'][content]"))?
        .attr("content")
        .ok()
}

fn title(doc: &Node) -> Result<String> {
    let title = meta(doc, "title").ok_or("parse_error")?;
    let title = title.trim_end_matches(" - Citytoon.org").trim();
    if title.is_empty() || protected(title) {
        return Err(REFUSED);
    }
    Ok(title.into())
}

fn reader(url: &Url) -> Result<ReaderEntry> {
    let doc = document(url)?;
    if doc.one(LOCK).is_some() {
        return Err(REFUSED);
    }
    let mut images = doc.all(FRENCH_IMAGES)?;
    if images.is_empty() {
        images = doc.all(READER_IMAGES)?;
    }
    let pages: Vec<_> = images
        .iter()
        .filter_map(|node| artwork(&node.attr("src").ok()?))
        .collect();
    if pages.is_empty() {
        return Err(REFUSED);
    }
    let cover = meta(&doc, "image")
        .and_then(|image| artwork(&image))
        .or_else(|| pages.first().cloned());
    Ok(ReaderEntry {
        url: url.clone(),
        title: title(&doc)?,
        cover,
        pages,
    })
}

struct PublicIndex {
    public: BTreeSet<String>,
    checked: Value,
}

impl PublicIndex {
    fn load() -> Result<Self> {
        let map = site_url("/comic-sitemap.xml").ok_or("internal_error")?;
        let body = port::request(
            map.as_str(),
            "GET",
            headers("application/xml,text/xml;q=0.9,*/*;q=0.8"),
            None,
        )?;
        let doc = Node::parse(&body)?;
        let mut public = BTreeSet::new();
        for loc in doc.all("urlset > url > loc")? {
            if let Some(url) = comic_url(&loc.text()?) {
                public.insert(url.path().into());
            }
        }
        if public.is_empty() {
            return Err("parse_error");
        }
        let checked = serde_json::from_str(AVAILABILITY).map_err(|_| "internal_error")?;
        Ok(Self { public, checked })
    }

    // Yoast omits password-protected posts from this site's live sitemap.
    // The captured DOM audit separates current comics from unspliced previews.
    // Check new permalinks against the actual anonymous reader before listing.
    fn public_title(&self, url: &Url) -> Result<Option<String>> {
        if !self.public.contains(url.path()) {
            return Ok(None);
        }
        if let Some(known) = self.checked.get(url.path()) {
            return Ok((known[1].as_u64().unwrap_or(0) > 0)
                .then(|| known[0].as_str().unwrap_or("").to_string()));
        }
        match reader(url) {
            Ok(entry) => Ok(Some(entry.title)),
            Err(REFUSED | "not_found") => Ok(None),
            Err(error) => Err(error),
        }
    }
}

fn comic_slug(url: &Url) -> &str {
    url.path()
        .trim_start_matches("/comic/")
        .trim_end_matches('/')
}

fn one_shot(url: Url, title: String, cover: Option<Url>) -> Work {
    Work {
        id: format!("manga:{}", comic_slug(&url)),
        title,
        url,
        cover,
    }
}

fn series(url: Url, index: &PublicIndex) -> Result<(Work, Vec<(Url, String)>)> {
    let slug = series_slug(&url).ok_or("invalid_request")?;
    let doc = document(&url)?;
    if doc.one(LOCK).is_some() {
        return Err(REFUSED);
    }
    let mut seen = BTreeSet::new();
    let mut chapters = Vec::new();
    for link in doc.all(SERIES_LINKS)? {
        let Some(url) = comic_url(&link.attr("href")?) else {
            continue;
        };
        let title = link.text()?;
        if !protected(&title) && seen.insert(url.clone()) {
            if let Some(original_title) = index.public_title(&url)? {
                chapters.push((url, original_title));
            }
        }
    }
    if chapters.is_empty() {
        return Err(REFUSED);
    }
    let work = Work {
        id: format!("manga:series:{slug}"),
        title: title(&doc)?,
        cover: meta(&doc, "image").and_then(|image| artwork(&image)),
        url,
    };
    Ok((work, chapters))
}

fn page_number(args: &Value) -> Result<usize> {
    match &args["page"]["cursor"] {
        Value::Null => Ok(1),
        Value::String(value) => value
            .parse::<usize>()
            .ok()
            .filter(|p| *p > 1)
            .ok_or("invalid_request"),
        _ => Err("invalid_request"),
    }
}

fn archive_route(category: &str, page: usize) -> Result<Url> {
    if category == "sport" {
        let mut url = site_url("/series/sport/").ok_or("internal_error")?;
        if page > 1 {
            url.query_pairs_mut()
                .append_pair("comics_paged", &page.to_string())
                .append_pair("blog_paged", "1");
        }
        return Ok(url);
    }
    let mut path = if category.is_empty() {
        String::new()
    } else {
        format!("collection/{category}/")
    };
    if page > 1 {
        path.push_str(&format!("page/{page}/"));
    }
    let mut url = site_url(&format!("/{path}")).ok_or("internal_error")?;
    url.query_pairs_mut().append_pair("post_type", "comic");
    Ok(url)
}

fn listing(request: &[u8], args: &Value) -> Result<Value> {
    let page = page_number(args)?;
    let id = args["listingId"].as_str().ok_or("invalid_request")?;
    let category = port::filter(args, "collection", CATEGORIES)?;
    if !matches!(id, "archive" | "webtoons") {
        return Err("invalid_request");
    }
    let featured = id == "webtoons";
    let grouped = !featured && category == "series";
    if (featured || grouped) && page > 1 {
        return Ok(port::items(Vec::new(), None));
    }
    let index = PublicIndex::load()?;
    let mut items = Vec::new();
    if grouped {
        for slug in SERIES {
            let url = site_url(&format!("/{slug}/")).ok_or("internal_error")?;
            match series(url, &index) {
                Ok((work, _)) => items.push(work.item(request)),
                Err(REFUSED | "not_found") => {}
                Err(code) => return Err(code),
            }
        }
        return Ok(port::items(items, None));
    }
    let url = if featured {
        site_url("/les-webtoons/").ok_or("internal_error")?
    } else {
        archive_route(category, page)?
    };
    let doc = document(&url)?;
    let selector = if featured {
        "main article.eael-grid-post"
    } else if category == "sport" {
        "#comic-archive-list #comic-list > li"
    } else {
        "#comic-grid .comic-thumbnail-wrapper"
    };
    let mut seen = BTreeSet::new();
    for card in doc.all(selector)? {
        let link = card.one(if featured {
            ".eael-entry-title a[href]"
        } else {
            "a[href]"
        });
        let Some(link) = link else {
            continue;
        };
        let Some(url) = comic_url(&link.attr("href")?) else {
            continue;
        };
        if !featured && category.is_empty() && url.path() == WITHOUT_ARCHIVE_THUMBNAIL {
            continue;
        }
        let heading = if !featured && category == "sport" {
            card.require(".comic-title")?.text()?
        } else {
            link.text()?
        };
        if seen.insert(url.clone()) && !protected(&heading) && card.one(PROTECTED_CARD).is_none() {
            if let Some(title) = index.public_title(&url)? {
                let image = card
                    .one("img[src]")
                    .and_then(|node| artwork(&node.attr("src").ok()?));
                items.push(
                    one_shot(url, if heading.is_empty() { title } else { heading }, image)
                        .item(request),
                );
            }
        }
    }
    let next = page.checked_add(1).ok_or("invalid_request")?;
    let pagination = if category == "sport" {
        "#comic-archive-list nav.pagination a.next[href]"
    } else {
        "main .nav-previous a[href]"
    };
    let has_next = !featured
        && doc
            .one(pagination)
            .and_then(|a| site_url(&a.attr("href").ok()?))
            .is_some_and(|url| archive_route(category, next).ok().as_ref() == Some(&url));
    if !featured && category.is_empty() && !has_next {
        let url = comic_url(WITHOUT_ARCHIVE_THUMBNAIL).ok_or("internal_error")?;
        if index.public_title(&url)?.is_some() {
            match reader(&url) {
                Ok(entry) => {
                    items.push(one_shot(entry.url, entry.title, entry.cover).item(request))
                }
                Err(REFUSED | "not_found") => {}
                Err(code) => return Err(code),
            }
        }
    }
    Ok(port::items(items, has_next.then_some(next)))
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).and_then(|_| {
            let archive = label(request, "listing.archive", "Webtoon archive")?;
            let featured = label(request, "listing.webtoons", "Webtoon selection")?;
            Ok(json!({"listings":[
                {"id":"archive","name":archive,"supportsPaging":true,"supportsFilters":true},
                {"id":"webtoons","name":featured,"supportsPaging":false,"supportsFilters":false},
            ]}))
        }),
    )
}

fn run_get_filters(request: &[u8]) -> u32 {
    port::write_result("get_filters", port::input(request).and_then(|_| {
        let collection = label(request, "filter.collection", "Collection")?;
        let all = label(request, "filter.all", "All")?;
        let options = [("", all.as_str()), CATEGORIES[1], CATEGORIES[2], CATEGORIES[3]];
        Ok(json!({"filters":[port::select("collection", &collection, "browse", &options)],"useSearchForFilters":false}))
    }))
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| listing(request, &input["args"])),
    )
}

fn search_url(query: &str, page: usize) -> Result<Url> {
    let path = if page == 1 {
        "/".into()
    } else {
        format!("/page/{page}/")
    };
    let mut url = site_url(&path).ok_or("internal_error")?;
    url.query_pairs_mut().append_pair("s", query);
    Ok(url)
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let query = args["query"].as_str().unwrap_or("").trim();
            if query.is_empty() {
                return listing(request, &json!({"listingId":"archive","page":args["page"]}));
            }
            let page = page_number(args)?;
            let doc = document(&search_url(query, page)?)?;
            let mut items = Vec::new();
            let candidates = doc.all("main article")?;
            if !candidates.is_empty() {
                let index = PublicIndex::load()?;
                for article in candidates {
                    let Some(heading) = article.one(".entry-title a[href]") else {
                        continue;
                    };
                    let heading_text = heading.text()?;
                    let summary = article
                        .one(".entry-summary")
                        .and_then(|x| x.text().ok())
                        .unwrap_or_default();
                    if protected(&heading_text)
                        || protected(&summary)
                        || article.one(PROTECTED_CARD).is_some()
                    {
                        continue;
                    }
                    let href = heading.attr("href")?;
                    if let Some(url) = comic_url(&href) {
                        if index.public_title(&url)?.is_some() {
                            let image = article
                                .one(".post-thumbnail img[src]")
                                .and_then(|node| artwork(&node.attr("src").ok()?));
                            items.push(one_shot(url, heading_text, image).item(request));
                        }
                    } else if let Some(url) =
                        site_url(&href).filter(|url| series_slug(url).is_some())
                    {
                        match series(url, &index) {
                            Ok((work, _)) => items.push(work.item(request)),
                            Err(REFUSED | "not_found") => {}
                            Err(code) => return Err(code),
                        }
                    }
                }
            }
            let next = page.checked_add(1).ok_or("invalid_request")?;
            let expected = search_url(query, next)?;
            let has_next = doc
                .one("main .nav-previous a[href]")
                .and_then(|a| site_url(&a.attr("href").ok()?))
                .is_some_and(|url| {
                    url.path() == expected.path() && url.query_pairs().eq(expected.query_pairs())
                });
            Ok(port::items(items, has_next.then_some(next)))
        }),
    )
}

fn id_slug<'a>(args: &'a Value, key: &str, prefix: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .and_then(|id| id.strip_prefix(prefix))
        .filter(|slug| !slug.is_empty() && !slug.contains(['/', '?', '#']))
        .ok_or("invalid_request")
}

fn comic_by_slug(slug: &str) -> Result<ReaderEntry> {
    reader(&comic_url(&format!("/comic/{slug}/")).ok_or("invalid_request")?)
}

fn series_by_slug(slug: &str) -> Result<(Work, Vec<(Url, String)>)> {
    series(
        site_url(&format!("/{slug}/")).ok_or("invalid_request")?,
        &PublicIndex::load()?,
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let slug = id_slug(&input["args"], "mangaId", "manga:")?;
            let work = match slug.strip_prefix("series:") {
                Some(slug) => series_by_slug(slug)?.0,
                None => {
                    let entry = comic_by_slug(slug)?;
                    one_shot(entry.url, entry.title, entry.cover)
                }
            };
            Ok(json!({"manga":work.item(request)}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let slug = id_slug(&input["args"], "mangaId", "manga:")?;
    let manga = input["args"]["mangaId"].as_str().ok_or("invalid_request")?;
    if let Some(series_slug) = slug.strip_prefix("series:") {
        let (_, entries) = series_by_slug(series_slug)?;
        let ids: Vec<_> = entries
            .iter()
            .map(|(url, _)| format!("chapter:{}", comic_slug(url)))
            .collect();
        let chapters: Vec<_> = entries
            .iter()
            .zip(&ids)
            .map(|((url, title), id)| {
                let mut chapter = Chapter::new(id.as_bytes(), manga.as_bytes(), title.as_bytes());
                chapter.url = Some(url.as_str().as_bytes());
                chapter.language = Some(LANGUAGE.as_bytes());
                chapter
            })
            .collect();
        return ChapterResponse::ordered(
            payload_buf(),
            request,
            ChapterOrder::OldestFirst,
            &chapters,
        )
        .map_err(port::chapter_error);
    }
    let entry = comic_by_slug(slug)?;
    let id = format!("chapter:{slug}");
    let mut chapter = Chapter::new(id.as_bytes(), manga.as_bytes(), entry.title.as_bytes());
    chapter.url = Some(entry.url.as_str().as_bytes());
    chapter.language = Some(LANGUAGE.as_bytes());
    chapter.page_count = Some(entry.pages.len());
    ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let slug = id_slug(args, "chapterId", "chapter:")?;
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let pages: Vec<_> = comic_by_slug(slug)?
                .pages
                .into_iter()
                .enumerate()
                .map(|(i, url)| port::page(i, id, url))
                .collect();
            Ok(json!({"pages":pages}))
        }),
    )
}
