use super::archive;
use alloc::{collections::BTreeSet, format, string::String};
use koma_source_sdk::chapters::{
    Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters,
};

const SOURCE_ID: &str = "com.breakingcatnews.en.koma";
const TITLE: &str = "Breaking Cat News";
const WORK_TITLE: &str = TITLE;
const LANGUAGE: &str = "en";
const CREATOR: &str = "Georgia Dunn";
const STATUS: &str = "completed";
const SEARCH_ALIAS: &str = "Past Reports";
const HOME: &str = "https://www.breakingcatnews.com/";
const ARCHIVE_URL: &str = "https://www.breakingcatnews.com/past-reports/";
const FIRST_REPORT: &str = "https://www.breakingcatnews.com/comic/everything-is-broken/";
const COVER: &str =
    "https://www.breakingcatnews.com/wp-content/uploads/2014/03/Breaking-Cat-News-012.jpg";
const WORK_ID: &str = "manga:breaking-cat-news";
const CHAPTER_PREFIX: &str = "chapter:breaking-cat-news:";
// A report includes WordPress comments. The observed last Weather report
// already exceeds 256 KiB before the host wraps and escapes the HTML.
const HTTP_BYTES: usize = 1024 * 1024;
const BODY_BYTES: usize = 768 * 1024;

include!("description.rs");
include!("../../single_work_source.rs");

struct Topic {
    key: String,
    title: String,
    reports: Vec<(Url, String)>,
}

fn load_archive() -> Result<Vec<Topic>> {
    let document = Node::parse(&port::get(ARCHIVE_URL)?)?;
    let mut topics = Vec::new();
    let mut seen_topics = BTreeSet::new();
    let mut seen_reports = BTreeSet::new();
    for group in document.all(".comic-archive-chapter-wrap")? {
        let marker = group
            .require("div[class^='comic-archive-image-']")?
            .attr("class")?;
        let key = marker
            .split_whitespace()
            .find_map(|class| class.strip_prefix("comic-archive-image-"))
            .and_then(archive::key)
            .ok_or("parse_error")?;
        let title = group.require(".comic-archive-chapter")?.text()?;
        if title.is_empty() || !seen_topics.insert(String::from(key)) {
            return Err("parse_error");
        }
        let mut reports = Vec::new();
        for link in group.all(".comic-archive-title a[href]")? {
            let url = archive::report_url(port::absolute(ARCHIVE_URL, &link.attr("href")?)?)
                .ok_or("parse_error")?;
            if seen_reports.insert(url.clone()) {
                reports.push((url, link.text()?));
            }
        }
        if !reports.is_empty() {
            topics.push(Topic {
                key: String::from(key),
                title,
                reports,
            });
        }
    }
    if topics.is_empty() {
        return Err("parse_error");
    }
    Ok(topics)
}

fn artwork_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw).map_err(|_| "invalid_request")?;
    if !archive::is_site(&url)
        || !url.path().starts_with("/wp-content/uploads/")
        || url.fragment().is_some()
    {
        return Err("invalid_request");
    }
    url.set_scheme("https").map_err(|_| "invalid_request")?;
    Ok(url)
}

fn report_image(url: &Url) -> Result<Url> {
    let document = Node::parse(&port::get(url.as_str())?)?;
    let src = document
        .one("#comic img[src]")
        .ok_or("chapter_unavailable")?
        .attr("src")?;
    artwork_url(url.as_str(), &src)
}

fn detail_cover() -> Result<Url> {
    report_image(&Url::parse(FIRST_REPORT).map_err(|_| "internal_error")?)
}

fn resolve_image(raw: &str) -> Result<Url> {
    let url = port::absolute(HOME, raw).map_err(|_| "invalid_request")?;
    match archive::report_url(url) {
        Some(report) => report_image(&report),
        None => artwork_url(HOME, raw),
    }
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    let mut catalog = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    if cursor(args)?.is_none() {
        for topic in load_archive()? {
            let id = format!("{CHAPTER_PREFIX}{}", topic.key);
            let mut chapter =
                Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), topic.title.as_bytes());
            chapter.language = Some(LANGUAGE.as_bytes());
            chapter.page_count = Some(topic.reports.len());
            // Topics are parallel archive categories. Only reports within one
            // topic have a verified reading sequence in Past Reports.
            catalog
                .push(chapter, ChapterPlacement::ManualOnly)
                .map_err(port::chapter_error)?;
        }
    }
    catalog
        .finish(ChapterPage::Complete)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result("get_pages", port::input(request).and_then(|input| {
        let key = archive::key(chapter_key(&input["args"])?).ok_or("invalid_request")?;
        let topic = load_archive()?.into_iter().find(|topic| topic.key == key).ok_or("not_found")?;
        // The image resolver will fetch exactly one report selected by the reader.
        let pages: Vec<_> = topic.reports.into_iter().enumerate().map(|(index, (url, title))| {
            json!({"id": url.path(), "index": index, "title": title, "image": {"kind":"url", "url":url.as_str()}})
        }).collect();
        Ok(json!({"pages": pages}))
    }))
}

koma_source_sdk::koma_source_exports!("breakingcatnews_en", typed_chapters, chapter_failure);
