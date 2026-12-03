use super::viewer;
use alloc::{collections::BTreeSet, format};
use koma_source_sdk::chapters::{
    Chapter, ChapterNumber, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters,
};

const SOURCE_ID: &str = "com.hatopop.ja.koma";
const TITLE: &str = "みつばの";
const WORK_TITLE: &str = "小学生勇者";
const LANGUAGE: &str = "ja";
const CREATOR: &str = "わかさ";
const STATUS: &str = "ongoing";
const SEARCH_ALIAS: &str = "Little Hero";
const HOME: &str = "https://hatopop.com/syoyu/";
const COVER: &str = "https://hatopop.com/syoyu/img/mc01.jpg";
const WORK_ID: &str = "manga:little-hero";
const CHAPTER_PREFIX: &str = "chapter:little-hero:";
const HTTP_BYTES: usize = 128 * 1024;
const BODY_BYTES: usize = 96 * 1024;
const VIEWER_LINK: &str = "#s1 a[href^='comic/viewer/']";

include!("description.rs");
include!("../../single_work_source.rs");

fn resolve_image(raw: &str) -> Result<Url> {
    let url = port::absolute(HOME, raw).map_err(|_| "invalid_request")?;
    if url.scheme() != "https"
        || url.host_str() != Some("hatopop.com")
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !(url.path().starts_with("/syoyu/comic/viewer/")
            || url.path().starts_with("/syoyu/img/"))
        || !url.path().ends_with(".jpg")
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn detail_cover() -> Result<Url> {
    let document = Node::parse(&port::get(HOME)?)?;
    let thumbnail = document
        .require(VIEWER_LINK)?
        .require("img[src]")?
        .attr("src")?;
    resolve_image(&thumbnail)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    let mut catalog = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    if cursor(args)?.is_some() {
        return catalog
            .finish(ChapterPage::Complete)
            .map_err(port::chapter_error);
    }
    let document = Node::parse(&port::get(HOME)?)?;
    let links = document.all(VIEWER_LINK)?;
    if links.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut main_position = 0;
    let mut extra_position = 0;
    for link in links {
        let url = port::absolute(HOME, &link.attr("href")?)?;
        let key = viewer::episode_key(url.path()).ok_or("parse_error")?;
        if !seen.insert(alloc::string::String::from(key)) {
            continue;
        }
        let id = format!("{CHAPTER_PREFIX}{key}");
        let title = link.text()?;
        if title.is_empty() {
            return Err("parse_error");
        }
        let mut chapter = Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), title.as_bytes());
        chapter.url = Some(url.as_str().as_bytes());
        chapter.language = Some(LANGUAGE.as_bytes());
        // Author catalogue has two separate sections. Preserve each section's
        // order without making the last main episode lead into the first extra.
        let (group, position) = if key.starts_with("ex") {
            (b"extras".as_slice(), &mut extra_position)
        } else {
            chapter.chapter_number = Some(ChapterNumber::Text(key.as_bytes()));
            (b"main".as_slice(), &mut main_position)
        };
        catalog
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group,
                    position: *position,
                },
            )
            .map_err(port::chapter_error)?;
        *position += 1;
    }
    catalog
        .finish(ChapterPage::Complete)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let key = chapter_key(&input["args"])?;
            let path = viewer::viewer_path(key).ok_or("invalid_request")?;
            let url = port::absolute(HOME, &path)?;
            let document = Node::parse(&port::get(url.as_str())?)?;
            let mut range = None;
            for script in document.all("script:not([src])")? {
                if let Some(pages) = viewer::page_range(&script.text()?, key) {
                    if range.replace(pages).is_some() {
                        return Err("parse_error");
                    }
                }
            }
            let id = format!("{CHAPTER_PREFIX}{key}");
            let pages = range
                .ok_or("parse_error")?
                .enumerate()
                .map(|(index, file_number)| {
                    let image =
                        port::absolute(url.as_str(), &viewer::image_name(key, file_number))?;
                    Ok(port::page(index, &id, image))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(json!({"pages": pages}))
        }),
    )
}

koma_source_sdk::koma_source_exports!("hatopop_ja", typed_chapters, chapter_failure);
