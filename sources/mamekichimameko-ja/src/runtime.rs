use super::{
    article::{image, numbered_id, panel, post_id, DEFAULT_COVER, HOME},
    description::{DESCRIPTION, METADATA},
};
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterResponse, ChapterResult},
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use port::{Node, Result};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const NAME: &str = "まめきちまめこニートの日常";
const CREATOR: &str = "まめきちまめこ";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.mamekichimameko.ja.koma",
    name: NAME,
    language: "ja",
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

const CATEGORIES: &[(&str, &str)] = &[
    ("1244058", "ペット"),
    ("1244029", "家族ネタ"),
    ("1244060", "あるある"),
    ("1244056", "THEニート"),
    ("1244030", "まめこと友達"),
    ("1244050", "愚かなる者達"),
    ("1248374", "悲しみのまめこ"),
    ("1244031", "まめこのゲーム日記"),
    ("1248016", "ニート、他人と関わるカテゴリ"),
    ("1261478", "ポニキ姉吉☆夫妻"),
    ("1244032", "うめぇや！"),
    ("1244051", "女子力向上まめこ委員会"),
];

koma_source_sdk::koma_source_buffers! {
    payload: 64 * 1024, http_out: 512 * 1024, body: 384 * 1024,
    http_req: 4096, scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

fn id_arg(value: &Value, prefix: &str) -> Result<u32> {
    value
        .as_str()
        .and_then(|id| id.strip_prefix(prefix))
        .and_then(numbered_id)
        .ok_or("invalid_request")
}

fn post_url(id: u32) -> String {
    format!("{HOME}archives/{id}.html")
}

fn item(id: u32, title: &str, cover: &Url) -> Value {
    json!({
        "id":format!("manga:{id}"), "title":title, "cover":{"kind":"url","url":cover.as_str()},
        "authors":[CREATOR], "artists":[CREATOR], "language":"ja", "status":"completed",
        "contentRating":"safe", "links":[{"kind":"source","url":post_url(id)}]
    })
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result(
        "get_listings",
        port::input(request).map(|_| {
            let listings: Vec<_> = CATEGORIES.iter().map(|(id, title)| {
            json!({"id":id,"name":title,"supportsPaging":true,"supportsFilters":false})
        }).collect();
            json!({"listings":listings})
        }),
    )
}

fn document(url: &str) -> Result<Node> {
    // Livedoor serves separate desktop and smartphone templates. These
    // archive cards and article selectors use the desktop template.
    Node::parse(&port::request(
        url,
        "GET",
        json!({
            "Accept": "text/html",
            "User-Agent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36",
        }),
        None,
    )?)
}

fn browse(args: &Value, mut url: Url) -> Result<Value> {
    let page = match &args["page"]["cursor"] {
        Value::Null => 1,
        Value::String(value) => numbered_id(value)
            .filter(|page| *page > 1)
            .ok_or("invalid_request")?,
        _ => return Err("invalid_request"),
    };
    if page > 1 {
        url.query_pairs_mut().append_pair("p", &page.to_string());
    }
    let doc = document(url.as_str())?;
    let mut results = Vec::new();
    let mut seen = BTreeSet::new();
    for card in doc.all("article.article .thumbBlock a[itemprop=url]")? {
        let post = port::absolute(HOME, &card.attr("href")?)?;
        if post.host_str() != Some("mamekichimameko.blog.jp") {
            continue;
        }
        let Some(id) = post_id(post.path()) else {
            continue;
        };
        let Some(thumb) = card.one(".thumbImg img[src]") else {
            continue;
        };
        let Some(cover) = image(&thumb.attr("src")?).filter(|url| url.as_str() != DEFAULT_COVER)
        else {
            continue;
        };
        let title = card.require(".article-title")?.text()?;
        if !title.is_empty() && seen.insert(id) {
            results.push(item(id, &title, &cover));
        }
    }
    let next = match doc.one(".pager .paging-next a[rel=next][href]") {
        Some(link) => {
            let next = port::absolute(HOME, &link.attr("href")?)?;
            // Only continue on the same archive and exact successor advertised by Livedoor.
            let next_page = next
                .query_pairs()
                .find(|(key, _)| key == "p")
                .and_then(|(_, value)| numbered_id(&value))
                .ok_or("parse_error")?;
            if next.origin() != url.origin()
                || next.path() != url.path()
                || Some(next_page) != page.checked_add(1)
            {
                return Err("parse_error");
            }
            Some(next_page as usize)
        }
        None => None,
    };
    Ok(port::items(results, next))
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let id = args["listingId"].as_str().ok_or("invalid_request")?;
            if !CATEGORIES.iter().any(|(category, _)| *category == id) {
                return Err("invalid_request");
            }
            browse(
                args,
                port::absolute(HOME, &format!("archives/cat_{id}.html"))?,
            )
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let query = args["query"].as_str().ok_or("invalid_request")?.trim();
            if query.chars().count() > 100 {
                return Err("invalid_request");
            }
            let mut url = port::absolute(HOME, "search/")?;
            if query.is_empty() {
                return Ok(port::items(Vec::new(), None));
            }
            url.path_segments_mut()
                .map_err(|_| "internal_error")?
                .pop_if_empty()
                .push(query);
            browse(args, url)
        }),
    )
}

struct Story {
    title: String,
    date: Option<String>,
    cover: Url,
    pages: Vec<Url>,
}

fn story(id: u32) -> Result<Story> {
    let url = post_url(id);
    let doc = document(&url)?;
    let canonical = doc.require("link[rel=canonical][href]")?.attr("href")?;
    if canonical != url {
        return Err("chapter_unavailable");
    }
    let title = doc.require("article .article-title")?.text()?;
    let date = doc
        .one("article time[itemprop=datePublished]")
        .and_then(|node| node.attr("datetime").ok());
    let body = doc.require("[itemprop=articleBody] .article-body-inner")?;
    // Off-site/shop/blog links in the body are recommendations and promotional
    // material. A direct Livedoor image link around a panel remains readable.
    let mut linked = BTreeSet::new();
    for a in body.all("a[href]")? {
        if image(&a.attr("href")?).is_none() {
            for img in a.all("img[src]")? {
                linked.insert(img.attr("src")?);
            }
        }
    }
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();
    // Some of the original 2015 posts use bare img tags for their panels.
    for img in body.all("img.pict[src], img[src][width][height]")? {
        let raw = img.attr("src")?;
        let alt = img.attr("alt").unwrap_or_default();
        let dim = |name| img.attr(name).ok().and_then(|value| value.parse().ok());
        if linked.contains(&raw) || !panel(dim("width"), dim("height"), &alt) {
            continue;
        }
        // The author publishes comic panels as PNG. JPEGs in the same
        // body include ordinary photos and unlinked merchandise notices.
        if let Some(url) =
            image(&raw).filter(|url| url.path().to_ascii_lowercase().ends_with(".png"))
        {
            if seen.insert(url.clone()) {
                pages.push(url);
            }
        }
    }
    let first = pages.first().ok_or("chapter_unavailable")?;
    let cover = doc
        .one("meta[property='og:image'][content]")
        .and_then(|node| image(&node.attr("content").ok()?))
        .filter(|url| url.as_str() != DEFAULT_COVER)
        .unwrap_or_else(|| first.clone());
    Ok(Story {
        title,
        date,
        cover,
        pages,
    })
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let id = id_arg(&input["args"]["mangaId"], "manga:")?;
            let story = story(id)?;
            let mut work = item(id, &story.title, &story.cover);
            let catalog = Catalog::from_metadata(METADATA).map_err(|_| "internal_error")?;
            let mut buffer = [0; 1024];
            work["description"] = json!(catalog
                .text(
                    &Context::from_request(request),
                    "source.description",
                    DESCRIPTION,
                    &mut buffer
                )
                .map_err(|_| "internal_error")?);
            Ok(json!({"manga":work}))
        }),
    )
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    let id = id_arg(&args["mangaId"], "manga:")?;
    if !args["page"]["cursor"].is_null() {
        return Err("invalid_request");
    }
    let story = story(id)?;
    let manga = format!("manga:{id}");
    let chapter_id = format!("chapter:{id}");
    let url = post_url(id);
    let mut chapter = Chapter::new(
        chapter_id.as_bytes(),
        manga.as_bytes(),
        story.title.as_bytes(),
    );
    chapter.url = Some(url.as_bytes());
    chapter.language = Some(b"ja");
    chapter.published_at = story.date.as_deref().map(str::as_bytes);
    chapter.page_count = Some(story.pages.len());
    ChapterResponse::single(payload_buf(), chapter).map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let id = id_arg(&args["chapterId"], "chapter:")?;
            if let Some(work) = args.get("mangaId") {
                if id_arg(work, "manga:")? != id {
                    return Err("invalid_request");
                }
            }
            let chapter_id = format!("chapter:{id}");
            let pages: Vec<_> = story(id)?
                .pages
                .into_iter()
                .enumerate()
                .map(|(index, url)| port::page(index, &chapter_id, url))
                .collect();
            Ok(json!({"pages":pages}))
        }),
    )
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = image(raw).ok_or("invalid_request")?;
            Ok(json!({"url":url.as_str(),"headers":{}}))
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

koma_source_sdk::koma_source_exports!("mamekichimameko_ja", typed_chapters, chapter_failure);
