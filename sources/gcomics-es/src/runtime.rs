use super::catalogue::*;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterResponse, ChapterResult},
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

const SITE: &str = "https://gcomics.online/";
const RATING: &str = "suggestive";
const DESCRIPTION: &str = "Winsor McCay’s Little Nemo goes on adventure after adventure in his dreams. Argentina’s Gcomics publishes a Spanish version of the classic newspaper strip alongside newer serials and independent work by Latin American creators.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.gcomics.online.es.koma",
    name: "Gcomics",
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
    filters: true,
    home: false,
    settings: false,
    credentials: false,
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 96 * 1024,
    http_out: 512 * 1024,
    body: 384 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("gcomics_es", typed_chapters, chapter_failure);

fn image_headers() -> Value {
    json!({"User-Agent":port::MOBILE_IMAGE_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8","Referer":SITE})
}

fn cover_descriptor(url: &str, request: &[u8]) -> Value {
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
use koma_source_sdk::{
    chapters::{ChapterNumber, ChapterOrder},
    localization::Catalog,
    runtime::Context,
};

const SECTIONS: &[(&str, &str)] = &[("", "全部"), ("webtoons", "Webtoons"), ("comics", "Comics")];

fn site_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = port::absolute(base, raw).ok()?;
    if !matches!(
        url.host_str(),
        Some("gcomics.online" | "www.gcomics.online")
    ) || url.port().is_some()
    {
        return None;
    }
    url.set_host(Some("gcomics.online")).ok()?;
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

fn image_url(base: &str, raw: &str) -> Option<Url> {
    site_url(base, raw).filter(|url| url.path().starts_with("/wp-content/uploads/"))
}

fn path_from_id<'a>(args: &'a Value, name: &str, prefix: &str) -> Result<&'a str> {
    args[name]
        .as_str()
        .and_then(|id| id.strip_prefix(prefix))
        .ok_or("invalid_request")
}

fn work_from_args(args: &Value) -> Result<&str> {
    let path = path_from_id(args, "mangaId", "manga:")?;
    work_path(path).ok_or("invalid_request")?;
    Ok(path)
}

fn slug_title(path: &str) -> String {
    let slug = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    let title = slug.replace('-', " ");
    let mut chars = title.chars();
    chars
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(chars)
        .collect()
}

fn image_from(node: &Node, base: &str) -> Option<Url> {
    image_url(base, &node.attr("src").ok()?)
}

fn manga(path: &str, title: &str, cover: Option<Url>, request: &[u8]) -> Value {
    let cover = match cover {
        Some(url) => cover_descriptor(url.as_str(), request),
        None => json!({"kind":"none"}),
    };
    json!({"id":format!("manga:{path}"),"title":title,"cover":cover,"language":"es",
        "contentRating":RATING,"links":[{"kind":"source","url":format!("{SITE}{}", &path[1..])}]})
}

fn section_entries(section: &str) -> Result<Vec<(String, String, Option<Url>)>> {
    let (url, selector) = match section {
        "webtoons" => (SITE, ".biblio a[href*='/serie/']"),
        "comics" => ("https://gcomics.online/comics/", "main .wp-caption a[href]"),
        _ => return Err("invalid_request"),
    };
    let doc = Node::parse(&port::get(url)?)?;
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for link in doc.all(selector)? {
        let Some(entry) = site_url(url, &link.attr("href")?) else {
            continue;
        };
        let path = format!("{}/", entry.path().trim_end_matches('/'));
        if entry.query().is_some() || work_path(&path).is_none() {
            continue;
        }
        // Match a:has(img) with selectors supported by both Koma HTML hosts.
        let image = link.one("img");
        if (section == "comics" && image.is_none()) || !seen.insert(path.clone()) {
            continue;
        }
        let cover = image.as_ref().and_then(|image| image_from(image, url));
        let title = image
            .and_then(|image| image.attr("alt").ok())
            .filter(|alt| !alt.trim().is_empty())
            .unwrap_or_else(|| slug_title(&path));
        entries.push((path, title, cover));
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    Ok(entries)
}

fn browse(args: &Value, section: &str, request: &[u8]) -> Result<Value> {
    let query = search_key(args["query"].as_str().unwrap_or(""));
    let mut output = Vec::new();
    if args["page"]["cursor"].is_null() {
        for kind in ["webtoons", "comics"]
            .into_iter()
            .filter(|kind| section.is_empty() || *kind == section)
        {
            for (path, title, cover) in section_entries(kind)? {
                if search_key(&title).contains(&query)
                    || search_key(&slug_title(&path)).contains(&query)
                {
                    output.push(manga(&path, &title, cover, request));
                }
            }
        }
    }
    Ok(port::items(output, None))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            browse(args, port::filter(args, "section", SECTIONS)?, request)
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
            browse(args, "", request)
        }),
    )
}

fn run_get_filters(request: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        port::input(request).and_then(|_| {
            let context = Context::from_request(request);
            let mut section = [0; 64];
            let mut default = [0; 64];
            let (name, all) = if context.environment().is_some() {
                let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
                    .map_err(|_| "internal_error")?;
                (
                    catalog
                        .text(&context, "filter.section", "栏目", &mut section)
                        .map_err(|_| "internal_error")?,
                    catalog
                        .text(&context, "filter.all", SECTIONS[0].1, &mut default)
                        .map_err(|_| "internal_error")?,
                )
            } else {
                ("栏目", SECTIONS[0].1)
            };
            let filters = port::select(
                "section",
                name,
                "search",
                &[("", all), SECTIONS[1], SECTIONS[2]],
            );
            Ok(json!({"useSearchForFilters":true,"filters":[filters]}))
        }),
    )
}

fn title(doc: &Node, series: bool) -> Result<String> {
    let title = doc
        .require(if series { "main h2" } else { "title" })?
        .text()?;
    let title = title.strip_suffix(" - Gcomics").unwrap_or(&title).trim();
    if title.is_empty() {
        return Err("parse_error");
    }
    Ok(title.to_string())
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let path = work_from_args(&input["args"])?;
            let url = format!("{SITE}{}", &path[1..]);
            let doc = Node::parse(&port::get(&url)?)?;
            let series = path.starts_with("/serie/");
            let section = if series { "webtoons" } else { "comics" };
            // Series pages have a wide banner. Prefer the portrait already published in the catalog.
            let cover = section_entries(section)
                .ok()
                .and_then(|entries| {
                    entries
                        .into_iter()
                        .find(|(id, _, _)| id == path)
                        .and_then(|(_, _, cover)| cover)
                })
                .or_else(|| {
                    doc.one(if series {
                        "main img.taxo-banner"
                    } else {
                        "main img"
                    })
                    .and_then(|node| image_from(&node, &url))
                });
            let mut result = manga(path, &title(&doc, series)?, cover, request);
            let mut authors = Vec::new();
            for author in doc.all("main a[href*='/autor/']")? {
                let name = author.text()?;
                if !name.is_empty() && !authors.contains(&name) {
                    authors.push(name);
                }
            }
            result["authors"] = json!(authors);
            if let Some(description) = doc.one("main .taxo-description") {
                result["description"] = json!(description.text()?);
            }
            Ok(json!({"manga":result}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let path = work_from_args(&input["args"])?;
    let url = format!("{SITE}{}", &path[1..]);
    let doc = Node::parse(&port::get(&url)?)?;
    let manga_id = format!("manga:{path}");
    if !path.starts_with("/serie/") {
        let id = format!("chapter:{path}");
        let title = title(&doc, false)?;
        let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), title.as_bytes());
        chapter.language = Some(b"es");
        chapter.url = Some(url.as_bytes());
        return ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error);
    }

    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    // The provider's series view lists newest first, with episode 0 still in the sequence.
    for link in doc.all("main a.ep-container")? {
        let url = site_url(&url, &link.attr("href")?).ok_or("parse_error")?;
        let path = format!("{}/", url.path().trim_end_matches('/'));
        if !episode_path(&path) || url.query().is_some() {
            return Err("parse_error");
        }
        if seen.insert(path.clone()) {
            let title = link.require(".texto")?.text()?;
            let number = link
                .attr("title")
                .ok()
                .and_then(|s| s.strip_prefix("Episode #")?.parse().ok());
            rows.push((
                format!("chapter:{path}"),
                format!("{SITE}{}", &path[1..]),
                title,
                number,
            ));
        }
    }
    if rows.is_empty() {
        return Err("chapter_unavailable");
    }
    let chapters: Vec<_> = rows
        .iter()
        .map(|(id, url, title, number)| {
            let mut chapter = Chapter::new(id.as_bytes(), manga_id.as_bytes(), title.as_bytes());
            chapter.chapter_number = number.map(ChapterNumber::Integer);
            chapter.language = Some(b"es");
            chapter.url = Some(url.as_bytes());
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
            let path = path_from_id(args, "chapterId", "chapter:")?;
            let episode = episode_path(path);
            if !episode && (work_path(path).is_none() || path.starts_with("/serie/")) {
                return Err("invalid_request");
            }
            let url = format!("{SITE}{}", &path[1..]);
            let doc = Node::parse(&port::get(&url)?)?;
            let selector = if episode {
                "main img.webtoon-item[src]"
            } else {
                "main img[src]"
            };
            let pages: Vec<_> = doc
                .all(selector)?
                .iter()
                .filter_map(|node| image_from(node, &url))
                .enumerate()
                .map(|(index, img)| {
                    port::page(index, args["chapterId"].as_str().unwrap_or(""), img)
                })
                .collect();
            if pages.is_empty() {
                return Err("chapter_unavailable");
            }
            Ok(json!({"pages":pages}))
        }),
    )
}
