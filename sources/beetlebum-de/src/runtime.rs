use super::provider::{self, SITE};
use alloc::{collections::BTreeSet, string::ToString};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    host,
    runtime::unix_time_ms,
};
use serde::Deserialize;
use wp_cursor::{wp_date, Cursor, WP_PAGE_SIZE};

#[path = "../../wordpress_rest_pages.rs"]
#[allow(dead_code)]
mod wordpress;
#[path = "../../wordpress_comic_cursor.rs"]
mod wp_cursor;

const SOURCE_ID: &str = "com.beetlebum.de.koma";
const TITLE: &str = "Beetlebum";
const LANGUAGE: &str = "de";
const WORK_ID: &str = "manga:beetlebum";
const CHAPTER_PREFIX: &str = "chapter:beetlebum:";
const CREATOR: &str = "Johannes Kretzschmar";
const STATUS: &str = "ongoing";
const HOME: &str = SITE;
const REFERER: &str = SITE;
const COVER: &str = "https://blog.beetlebum.de/wp-content/uploads/2013/08/hochzeitsrituale.jpg";
const PAYLOAD_BYTES: usize = 128 * 1024;
const HTTP_BYTES: usize = 768 * 1024;
const BODY_BYTES: usize = 384 * 1024;
const JSON_ACCEPT: &str = "application/json";
const ENTRY_FIELDS: &str = "id,link,slug,title,date_gmt,categories";
const GROUP: &str = "beetlebum";

include!("../../author_comic_archive.rs");
koma_source_sdk::koma_source_exports!("beetlebum_de", typed_chapters, chapter_failure);

#[derive(Deserialize)]
struct Entry {
    id: u32,
    link: String,
    slug: String,
    title: wordpress::Rendered,
    date_gmt: String,
    categories: Vec<u32>,
}

#[derive(Deserialize)]
struct Comic {
    #[serde(flatten)]
    entry: Entry,
    content: wordpress::Rendered,
}

impl Entry {
    fn title(&self) -> Result<String> {
        let title = plain_title(&self.title.rendered)?;
        // Some migrated 2005 comics have an empty REST title. The original
        // permalink still carries the archive entry name.
        if title.is_empty() {
            Ok(self.slug.replace('-', " "))
        } else {
            Ok(title)
        }
    }

    fn url(&self) -> Result<Url> {
        let url = port::absolute(SITE, &self.link)?;
        if url.scheme() != "https"
            || url.host_str() != Some("blog.beetlebum.de")
            || url.port().is_some()
            || self.id == 0
            || url.path() == "/"
        {
            return Err("parse_error");
        }
        Ok(url)
    }
}

fn image_request_url(raw: &str) -> Option<Url> {
    provider::artwork_url(SITE, raw)
}

fn images(comic: &Comic) -> Result<Vec<Url>> {
    if !provider::is_archive_post(comic.entry.id, &comic.entry.categories) {
        return Ok(Vec::new());
    }
    let body = &comic.content.rendered;
    if !body.contains("<img") {
        return Ok(Vec::new());
    }
    let base = comic.entry.url()?;
    let doc = Node::parse(body)?;
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for node in doc.all("img")? {
        let class = node.attr_bounded("class", 512).unwrap_or_default();
        let width = node
            .attr_bounded("width", 16)
            .ok()
            .and_then(|value| value.parse().ok());
        let height = node
            .attr_bounded("height", 16)
            .ok()
            .and_then(|value| value.parse().ok());
        if provider::is_decoration(&class, width, height) {
            continue;
        }
        let image = ["data-srcset", "srcset"]
            .into_iter()
            .find_map(|attr| provider::best_srcset(base.as_str(), &node.attr(attr).ok()?))
            .or_else(|| {
                ["data-orig-file", "data-lazy-src", "data-src", "src"]
                    .into_iter()
                    .find_map(|attr| provider::artwork_url(base.as_str(), &node.attr(attr).ok()?))
            });
        if let Some(image) = image {
            if !provider::is_supplement(comic.entry.id, &image) && seen.insert(image.clone()) {
                pages.push(image);
            }
        }
    }
    Ok(pages)
}

fn find_chapter(query: &str) -> Result<Option<String>> {
    const SEARCH_PAGE_SIZE: usize = 20;
    let mut url =
        Url::parse(&format!("{SITE}wp-json/wp/v2/posts")).map_err(|_| "internal_error")?;
    url.query_pairs_mut()
        .append_pair("search", query)
        .append_pair("per_page", "20")
        .append_pair("_fields", &format!("{ENTRY_FIELDS},content"));
    let mut page = 1u32;
    loop {
        let mut page_url = url.clone();
        page_url
            .query_pairs_mut()
            .append_pair("page", &page.to_string());
        let matches: Vec<Comic> =
            wordpress::page_with_headers(page_url.as_str(), page, headers(JSON_ACCEPT))?;
        let count = matches.len();
        for comic in matches {
            if !images(&comic)?.is_empty() {
                return comic.entry.title().map(Some);
            }
        }
        if count < SEARCH_PAGE_SIZE {
            return Ok(None);
        }
        if count > SEARCH_PAGE_SIZE {
            return Err("parse_error");
        }
        page = page.checked_add(1).ok_or("parse_error")?;
    }
}

fn archive_page(cursor: Cursor) -> Result<Vec<Entry>> {
    // An absolute UTC cutoff is converted to the site's own timezone by
    // WP_Date_Query. Keep the same cutoff when resuming a partial WP page.
    let before = wp_date(cursor.cutoff);
    let url = format!("{SITE}wp-json/wp/v2/posts?per_page={WP_PAGE_SIZE}&page={}&orderby=date&order=asc&before={before}Z&_fields={ENTRY_FIELDS}", cursor.page);
    wordpress::page_with_headers(&url, cursor.page, headers(JSON_ACCEPT))
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    let mut position = match cursor(args)? {
        Some(token) => Cursor::decode(token, GROUP).ok_or("invalid_request")?,
        None => Cursor::first(unix_time_ms().map_err(|_| "internal_error")? / 1000),
    };
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(WP_PAGE_SIZE as u64)
        .clamp(1, WP_PAGE_SIZE as u64) as usize;
    let posts = archive_page(position)?;
    if posts.len() > WP_PAGE_SIZE || position.offset > posts.len() {
        return Err("parse_error");
    }

    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    let mut written = 0;
    let mut seen = BTreeSet::new();
    for post in &posts[position.offset..] {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let ordinal = position.position();
        position.offset += 1;
        if !provider::is_archive_post(post.id, &post.categories) || !seen.insert(post.id) {
            continue;
        }
        let url = post.url()?;
        let title = post.title()?;
        let chapter_id = format!("{CHAPTER_PREFIX}{}", post.id);
        let date = format!("{}Z", post.date_gmt);
        let mut chapter = Chapter::new(chapter_id.as_bytes(), WORK_ID.as_bytes(), title.as_bytes());
        chapter.url = Some(url.as_str().as_bytes());
        chapter.language = Some(LANGUAGE.as_bytes());
        chapter.published_at = Some(date.as_bytes());
        writer
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: GROUP.as_bytes(),
                    position: ordinal,
                },
            )
            .map_err(port::chapter_error)?;
        written += 1;
        if written == limit {
            break;
        }
    }
    let next = if position.offset < posts.len() {
        Some(position.encode(GROUP))
    } else if posts.len() == WP_PAGE_SIZE {
        position.next_page().ok_or("parse_error")?;
        Some(position.encode(GROUP))
    } else {
        None
    };
    writer
        .finish(next.as_ref().map_or(ChapterPage::Complete, |token| {
            ChapterPage::NextCursor(token.as_bytes())
        }))
        .map_err(port::chapter_error)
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
            let url = format!("{SITE}wp-json/wp/v2/posts/{id}?_fields={ENTRY_FIELDS},content");
            let body = port::request(&url, "GET", headers(JSON_ACCEPT), None)?;
            let comic: Comic = serde_json::from_str(&body).map_err(|_| "parse_error")?;
            if comic.entry.id != id {
                return Err("chapter_unavailable");
            }
            page_table(chapter, images(&comic)?)
        }),
    )
}
