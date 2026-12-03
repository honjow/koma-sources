use super::catalogue::*;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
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

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://sarahburrini.com/";
const RATING: &str = "suggestive";
const DESCRIPTION: &str = "Personal webcomic site by German cartoonist Sarah Burrini, hosting her semi-autobiographical strip Das Leben ist kein Ponyhof and Die nebenberuflichen Abenteuer von Nerd Girl.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.sarahburrini.de.koma",
    name: "Sarah Burrini",
    language: "de",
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
    payload: 96 * 1024,
    http_out: 768 * 1024,
    body: 512 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("sarahburrini_de", typed_chapters, chapter_failure);

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
            .map_err(|_| "internal_error")?;
        let mut label = [0; 128];
        let name = catalog.text(
            &Context::from_request(request), "listing.popular", "Comics", &mut label,
        ).map_err(|_| "internal_error")?;
        Ok(json!({"listings":[{"id":"popular","name":name,"supportsPaging":false,"supportsFilters":false}]}))
    }))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            browse(args, args["query"].as_str().unwrap_or(""), request)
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
            Ok(browse(args, "", request))
        }),
    )
}

use alloc::collections::BTreeSet;

const AUTHOR: &str = "Sarah Burrini";
const PAGE_LIMIT: usize = 100;

struct Work {
    key: &'static str,
    id: &'static str,
    category: &'static str,
    title: &'static str,
    search_terms: &'static str,
    cover: &'static str,
    description: &'static str,
}

const WORKS: &[Work] = &[
    Work {
        key: "ponyhof",
        id: "manga:ponyhof",
        category: "das-leben-ist-kein-ponyhof",
        title: "Das Leben ist kein Ponyhof",
        search_terms: "Life Ain’t No Pony Farm, semi-autobiografisch, Alltag",
        cover: "https://sarahburrini.com/wp-content/uploads/2021/06/ponyhof_4_burrini_2020-05-22_cover-1024x1038.png",
        description: "Personal webcomic site by German cartoonist Sarah Burrini, hosting her semi-autobiographical strip Das Leben ist kein Ponyhof and Die nebenberuflichen Abenteuer von Nerd Girl.",
    },
    Work {
        key: "mini-ponyhof",
        id: "manga:mini-ponyhof",
        category: "mini-ponyhof",
        title: "Mini-Ponyhof",
        search_terms: "Mini Ponyhof, Alltag, Pony Farm",
        cover: "https://sarahburrini.com/wp-content/uploads/2021/01/minicomic2021.png",
        description: "Personal webcomic site by German cartoonist Sarah Burrini, hosting her semi-autobiographical strip Das Leben ist kein Ponyhof and Die nebenberuflichen Abenteuer von Nerd Girl.",
    },
    Work {
        key: "nerd-girl",
        id: "manga:nerd-girl",
        category: "die-nebenberuflichen-abenteuer-von-nerd-girl",
        title: "Die nebenberuflichen Abenteuer von Nerd Girl",
        search_terms: "Nerdgirl, Superheldin, Superhelden",
        cover: "https://sarahburrini.com/wp-content/uploads/2022/03/Die-nebenberuflichen-Abenteuer-von-Nerd-Girl-2.png",
        description: "Personal webcomic site by German cartoonist Sarah Burrini, hosting her semi-autobiographical strip Das Leben ist kein Ponyhof and Die nebenberuflichen Abenteuer von Nerd Girl.",
    },
];

impl Work {
    fn category_url(&self, page: usize) -> String {
        let base = format!("{SITE}category/comic/{}/", self.category);
        if page == 1 {
            base
        } else {
            format!("{base}page/{page}/")
        }
    }

    fn manga(&self, request: &[u8]) -> Value {
        let mut cover = json!({"kind":"url","url":self.cover});
        if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
            cover["headers"] = image_headers();
        }
        json!({"id":self.id,"title":self.title,"language":"de","contentRating":RATING,
            "authors":[AUTHOR],"artists":[AUTHOR],"cover":cover,
            "links":[{"kind":"source","url":self.category_url(1)}]})
    }
}

fn work(args: &Value) -> Result<&'static Work> {
    WORKS
        .iter()
        .find(|work| args["mangaId"].as_str() == Some(work.id))
        .ok_or("invalid_request")
}

fn browse(args: &Value, query: &str, request: &[u8]) -> Value {
    let query = search_key(query);
    let entries = if args["page"]["cursor"].is_null() {
        WORKS
            .iter()
            .filter(|work| {
                [work.title, work.search_terms, AUTHOR]
                    .iter()
                    .any(|text| search_key(text).contains(&query))
            })
            .map(|work| work.manga(request))
            .collect()
    } else {
        Vec::new()
    };
    port::items(entries, None)
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let work = work(&input["args"])?;
            let mut item = work.manga(request);
            item["description"] = json!(work.description);
            Ok(json!({"manga":item}))
        }),
    )
}

fn site_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw)?;
    if url.host_str() != Some("sarahburrini.com") || url.port().is_some() {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn document(url: &str) -> Result<Node> {
    let html = port::request(
        url,
        "GET",
        json!({"Accept":"text/html","User-Agent":port::MOBILE_IMAGE_AGENT}),
        None,
    )?;
    Node::parse(&html)
}

fn image_headers() -> Value {
    // Official uploads can refuse generic clients even when HTML is readable.
    json!({"User-Agent":port::MOBILE_IMAGE_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8","Referer":SITE})
}

struct Entry {
    post: u32,
    title: String,
    url: Url,
    published: String,
}

fn archive_page(work: &Work, page: usize) -> Result<(Vec<Entry>, bool)> {
    let url = work.category_url(page);
    let doc = document(&url)?;
    let category = format!("category-{}", work.category);
    let mut entries = Vec::new();
    for article in doc.all("article")? {
        let Some(link) = article.one(".elementor-post__title a[href]") else {
            continue;
        };
        let classes = article.attr("class")?;
        let post = classes
            .split_ascii_whitespace()
            .find_map(|class| class.strip_prefix("post-").and_then(post_number))
            .ok_or("parse_error")?;
        let chapter_url = site_url(&url, &link.attr("href")?)?;
        // Some comics use a flat permalink even though they belong to this
        // category. The WordPress class names express actual membership.
        if !chapter_url.path().starts_with("/comic/")
            || !classes
                .split_ascii_whitespace()
                .any(|class| class == category)
        {
            return Err("parse_error");
        }
        let published =
            date(&article.require(".elementor-post-date")?.text()?).ok_or("parse_error")?;
        entries.push(Entry {
            post,
            title: link.text()?,
            url: chapter_url,
            published,
        });
    }
    if entries.is_empty() {
        return Err("parse_error");
    }
    let next = doc
        .one("link[rel=next][href]")
        .or_else(|| doc.one("a.page-numbers.next[href]"));
    if let Some(link) = next {
        let next_url = site_url(&url, &link.attr("href")?)?;
        if next_url.as_str() != work.category_url(page.checked_add(1).ok_or("parse_error")?) {
            return Err("parse_error");
        }
        return Ok((entries, true));
    }
    Ok((entries, false))
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    let work = work(args)?;
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(PAGE_LIMIT as u64)
        .clamp(1, PAGE_LIMIT as u64) as usize;
    let mut cursor = match &args["page"]["cursor"] {
        Value::Null => Cursor::FIRST,
        Value::String(value) => Cursor::decode(value, work.key).ok_or("invalid_request")?,
        _ => return Err("invalid_request"),
    };
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    let mut remaining = limit;
    // The ordinary host creates independent instances. Resume from the
    // bookmarked WordPress page, re-reading only that partially consumed page.
    let next = loop {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let (entries, has_next) = archive_page(work, cursor.page)?;
        if cursor.offset >= entries.len() {
            return Err("invalid_request");
        }
        let rows = &entries[cursor.offset..];
        for row in rows.iter().take(remaining) {
            let id = format!("chapter:{}:{}", work.key, row.post);
            let mut chapter = Chapter::new(id.as_bytes(), work.id.as_bytes(), row.title.as_bytes());
            chapter.url = Some(row.url.as_str().as_bytes());
            chapter.published_at = Some(row.published.as_bytes());
            chapter.language = Some(b"de");
            writer
                .push(
                    chapter,
                    ChapterPlacement::InGroup {
                        group: work.key.as_bytes(),
                        position: cursor.position,
                    },
                )
                .map_err(port::chapter_error)?;
            cursor.position += 1;
        }
        if rows.len() > remaining {
            cursor.offset += remaining;
            break Some(cursor.encode(work.key));
        }
        if !has_next {
            break None;
        }
        remaining -= rows.len();
        cursor.page += 1;
        cursor.offset = 0;
        if remaining == 0 {
            break Some(cursor.encode(work.key));
        }
    };
    writer
        .finish(next.as_ref().map_or(ChapterPage::Complete, |cursor| {
            ChapterPage::NextCursor(cursor.as_bytes())
        }))
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let (key, number) = id
                .strip_prefix("chapter:")
                .and_then(|key| key.split_once(':'))
                .ok_or("invalid_request")?;
            let work = WORKS
                .iter()
                .find(|work| work.key == key)
                .ok_or("invalid_request")?;
            let post = post_number(number).ok_or("invalid_request")?;
            if args.get("mangaId").is_some() && args["mangaId"].as_str() != Some(work.id) {
                return Err("invalid_request");
            }
            // The Koma page request only guarantees the stable chapter ID. The
            // WordPress shortlink resolves that post independently of its slug.
            let shortlink = format!("{SITE}?p={post}");
            let doc = document(&shortlink)?;
            let article = doc.require("link[rel=canonical][href]")?.attr("href")?;
            let article = site_url(SITE, &article)?;
            if !article.path().starts_with("/comic/")
                || doc.require("link[rel=shortlink][href]")?.attr("href")? != shortlink
            {
                return Err("chapter_unavailable");
            }
            let selector = format!(
                ".elementor-location-single.post-{post}.category-{}",
                work.category
            );
            let body = doc.one(&selector).ok_or("chapter_unavailable")?;
            let mut seen = BTreeSet::new();
            let mut pages = Vec::new();
            for image in body.all(".elementor-widget-theme-post-featured-image img[src]")? {
                let url = site_url(article.as_str(), &image.attr("src")?)?;
                if !url.path().starts_with("/wp-content/uploads/") {
                    return Err("parse_error");
                }
                if seen.insert(url.to_string()) {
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

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = site_url(SITE, raw)?;
            if !url.path().starts_with("/wp-content/uploads/") {
                return Err("invalid_request");
            }
            Ok(json!({"url":url.as_str(),"headers":image_headers()}))
        }),
    )
}
