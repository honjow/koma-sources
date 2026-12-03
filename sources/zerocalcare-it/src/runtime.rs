use super::provider::{self, SITE};
use alloc::collections::BTreeSet;
use koma_source_sdk::chapters::{Chapter, ChapterOrder, ChapterResponse, ChapterResult};
use serde::Deserialize;

#[path = "../../wordpress_rest_pages.rs"]
#[allow(dead_code)]
mod wordpress;

const SOURCE_ID: &str = "com.zerocalcare.it.koma";
const TITLE: &str = "Zerocalcare";
const LANGUAGE: &str = "it";
const WORK_ID: &str = "manga:zerocalcare";
const CHAPTER_PREFIX: &str = "chapter:zerocalcare:";
const CREATOR: &str = "Zerocalcare";
const STATUS: &str = "completed";
const HOME: &str = "https://www.zerocalcare.net/storie-a-fumetti/";
const PARENT: u32 = 129;
const REFERER: &str = SITE;
const COVER: &str = "https://www.zerocalcare.net/wp-content/uploads/2024/01/1-4.jpg";
const PAYLOAD_BYTES: usize = 128 * 1024;
const HTTP_BYTES: usize = 512 * 1024;
const BODY_BYTES: usize = 256 * 1024;
const PAGE_SIZE: usize = 20;
const JSON_ACCEPT: &str = "application/json";

include!("../../author_comic_archive.rs");
koma_source_sdk::koma_source_exports!("zerocalcare_it", typed_chapters, chapter_failure);

#[derive(Deserialize)]
struct Entry {
    id: u32,
    link: String,
    title: wordpress::Rendered,
}

#[derive(Deserialize)]
struct Comic {
    id: u32,
    parent: u32,
    link: String,
    content: wordpress::Rendered,
}

fn entry_url(raw: &str) -> Result<Url> {
    let url = port::absolute(HOME, raw)?;
    let prefix = "/storie-a-fumetti/";
    if url.scheme() != "https"
        || url.host_str() != Some("www.zerocalcare.net")
        || url.port().is_some()
        || !url
            .path()
            .strip_prefix(prefix)
            .is_some_and(|path| !path.trim_matches('/').is_empty())
    {
        return Err("parse_error");
    }
    Ok(url)
}

fn archive_url(page: u32) -> Result<Url> {
    Url::parse(&format!(
        "{SITE}wp-json/wp/v2/pages?parent={PARENT}&per_page={PAGE_SIZE}&page={page}&_fields=id,link,title"
    )).map_err(|_| "internal_error")
}

fn find_chapter(query: &str) -> Result<Option<String>> {
    let mut url = archive_url(1)?;
    url.query_pairs_mut().append_pair("search", query);
    let entries: Vec<Entry> = wordpress::page_with_headers(url.as_str(), 1, headers(JSON_ACCEPT))?;
    entries
        .first()
        .map(|entry| plain_title(&entry.title.rendered))
        .transpose()
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    if cursor(args)?.is_some() {
        return Err("invalid_request");
    }

    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    let mut page = 1;
    loop {
        let url = archive_url(page)?;
        let batch: Vec<Entry> =
            wordpress::page_with_headers(url.as_str(), page, headers(JSON_ACCEPT))?;
        let count = batch.len();
        if count > PAGE_SIZE {
            return Err("parse_error");
        }
        for entry in batch {
            if entry.id == 0 {
                return Err("parse_error");
            }
            if seen.insert(entry.id) {
                let title = plain_title(&entry.title.rendered)?;
                let link = entry_url(&entry.link)?;
                entries.push((format!("{CHAPTER_PREFIX}{}", entry.id), title, link));
            }
        }
        if count < PAGE_SIZE {
            break;
        }
        page = page.checked_add(1).ok_or("parse_error")?;
    }
    if entries.is_empty() {
        return Err("parse_error");
    }

    // The official archive shows the newest blog stories first. Reverse the
    // complete provider order for sequential reading and older Koma clients.
    entries.reverse();
    let chapters: Vec<_> = entries
        .iter()
        .map(|(id, title, link)| {
            let mut chapter = Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), title.as_bytes());
            chapter.language = Some(LANGUAGE.as_bytes());
            chapter.url = Some(link.as_str().as_bytes());
            chapter
        })
        .collect();
    ChapterResponse::ordered(payload_buf(), request, ChapterOrder::OldestFirst, &chapters)
        .map_err(port::chapter_error)
}

fn image_request_url(raw: &str) -> Option<Url> {
    provider::image_url(raw)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let (chapter, key) = chapter_key(&input["args"])?;
            let id = key
                .parse::<u32>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or("invalid_request")?;
            let url = format!("{SITE}wp-json/wp/v2/pages/{id}?_fields=id,parent,link,content");
            let body = port::request(&url, "GET", headers(JSON_ACCEPT), None)?;
            let comic: Comic = serde_json::from_str(&body).map_err(|_| "parse_error")?;
            if comic.id != id || comic.parent != PARENT || entry_url(&comic.link).is_err() {
                return Err("chapter_unavailable");
            }
            let doc = Node::parse(&comic.content.rendered)?;
            let images = doc
                .all("img[src]")?
                .into_iter()
                .filter_map(|node| provider::image_url(&node.attr("src").ok()?))
                .collect();
            page_table(chapter, images)
        }),
    )
}
