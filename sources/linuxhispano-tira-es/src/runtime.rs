use super::provider;
use alloc::collections::BTreeMap;
use koma_source_sdk::{
    chapters::{Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult},
    host,
};

const SOURCE_ID: &str = "com.linuxhispano.tira.es.koma";
const TITLE: &str = "Tira de Linux Hispano";
const LANGUAGE: &str = "es";
const WORK_ID: &str = "manga:tira-de-linux-hispano";
const CHAPTER_PREFIX: &str = "chapter:tira-de-linux-hispano:";
const CREATOR: &str = "Daniel García";
const STATUS: &str = "completed";
const HOME: &str = "https://www.linuxhispano.net/tiralh/";
const ARCHIVE: &str = "https://tira.danigm.net/";
const REFERER: &str = ARCHIVE;
const COVER: &str = "https://tira.danigm.net/_images/paintball.png";
const PAYLOAD_BYTES: usize = 768 * 1024;
const HTTP_BYTES: usize = 512 * 1024;
const BODY_BYTES: usize = 256 * 1024;
const HTML_ACCEPT: &str = "text/html";
const ROUTES: &str = ".toctree-wrapper a[href^='all/']";

include!("../../author_comic_archive.rs");
koma_source_sdk::koma_source_exports!("linuxhispano_tira_es", typed_chapters, chapter_failure);

struct Strip {
    number: u32,
    href: String,
    title: String,
}

fn document(url: &str) -> Result<Node> {
    Node::parse(&port::request(url, "GET", headers(HTML_ACCEPT), None)?)
}

fn full_archive() -> Result<BTreeMap<u32, Strip>> {
    let doc = document(ARCHIVE)?;
    let mut entries = BTreeMap::new();
    for node in doc.all(ROUTES)? {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let href = node.attr_bounded("href", 512)?;
        let route = provider::strip_route(&href).ok_or("parse_error")?;
        let number = route.number;
        let title = provider::strip_title(&node.text()?, route.slug);
        if title.is_empty() {
            return Err("parse_error");
        }
        if let Some(previous) = entries.insert(
            number,
            Strip {
                number,
                href,
                title,
            },
        ) {
            if previous.href != entries[&number].href {
                return Err("parse_error");
            }
        }
    }
    // The author's completed archive is contiguous from 0000 to 1143.
    // A truncated index must fail instead of being treated as a complete catalog.
    if entries.len() < 1144 || entries.keys().copied().ne(0..entries.len() as u32) {
        return Err("parse_error");
    }
    Ok(entries)
}

fn find_chapter(query: &str) -> Result<Option<String>> {
    // The Sphinx search index truncates the run at 1,000 indexed entries.
    // Search the same complete HTML that supplies the chapter catalog.
    let archive = full_archive()?;
    let matched = archive
        .values()
        .filter_map(|strip| {
            let slug = provider::strip_route(&strip.href)?.slug;
            let rank = provider::match_rank(strip.number, &strip.title, slug, query)?;
            Some((rank, strip))
        })
        .min_by_key(|(rank, _)| *rank);
    Ok(matched.map(|(_, strip)| format!("{:04} {}", strip.number, strip.title)))
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    if cursor(args)?.is_some() {
        return Err("invalid_request");
    }
    let entries: Vec<_> = full_archive()?
        .into_values()
        .map(|strip| {
            let id = format!("{CHAPTER_PREFIX}{:04}", strip.number);
            let link = format!("{ARCHIVE}{}", strip.href);
            (id, link, strip)
        })
        .collect();
    let chapters: Vec<_> = entries
        .iter()
        .map(|(id, link, strip)| {
            let mut chapter =
                Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), strip.title.as_bytes());
            chapter.url = Some(link.as_bytes());
            chapter.language = Some(LANGUAGE.as_bytes());
            chapter.chapter_number = Some(ChapterNumber::Integer(strip.number as usize));
            chapter.page_count = Some(1);
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::OldestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn image_request_url(raw: &str) -> Option<Url> {
    provider::image_url(ARCHIVE, raw)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let (chapter, key) = chapter_key(&input["args"])?;
            let number = provider::chapter_number(key).ok_or("invalid_request")?;

            // Only a chapter number is persisted. Resolve its current permalink
            // from the author index so a filename edit cannot invalidate progress.
            let index = document(ARCHIVE)?;
            let selector = format!(".toctree-wrapper a[href^='all/{key}-']");
            let entry = index.one(&selector).ok_or("not_found")?;
            let href = entry.attr_bounded("href", 512)?;
            if provider::strip_route(&href).map(|route| route.number) != Some(number) {
                return Err("parse_error");
            }
            let url = format!("{ARCHIVE}{href}");
            let doc = document(&url)?;
            let images = doc
                .all(".body[role='main'] section img[src]")?
                .into_iter()
                .filter_map(|node| provider::image_url(&url, &node.attr("src").ok()?))
                .collect();
            page_table(chapter, images)
        }),
    )
}
