use super::feed::{self, BATCH};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
};
use koma_source_sdk::chapters::{
    Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters,
};

const SOURCE_ID: &str = "com.sofiaeotto.pt-br.koma";
const TITLE: &str = "Sofia e Otto";
const WORK_TITLE: &str = TITLE;
const LANGUAGE: &str = "pt-BR";
const CREATOR: &str = "Pedro Leite";
const STATUS: &str = "ongoing";
const SEARCH_ALIAS: &str = "Banco de Tiras";
const HOME: &str = "https://sofiaeotto2.blogspot.com/";
const FIRST_POST: &str = "8640924898236535734";
const COVER: &str = "https://blogger.googleusercontent.com/img/b/R29vZ2xl/AVvXsEjxBCvzzlVmkXI9SmNBFMWdzFcFxIgyghtsWqACG5xHTV7f8iHZ6aCCX5YixDDhuIknTneynH3auHh3QISjYtmB2Q0fUuNy7V6JssUItwo9FnG-m-gh2eVuOuKfqP2KxsY5l2ehvaX9IwA/s1600/Sofia-e-Otto-01.png";
const WORK_ID: &str = "manga:sofia-e-otto";
const CHAPTER_PREFIX: &str = "chapter:sofia-e-otto:";
const HTTP_BYTES: usize = 512 * 1024;
const BODY_BYTES: usize = 384 * 1024;

include!("description.rs");
include!("../../single_work_source.rs");

fn resolve_image(raw: &str) -> Result<Url> {
    let mut url = port::absolute(HOME, raw).map_err(|_| "invalid_request")?;
    let host = url.host_str().ok_or("invalid_request")?;
    if !(host == "blogger.googleusercontent.com" || host.ends_with(".bp.blogspot.com"))
        || url.port().is_some()
        || url.path() == "/"
    {
        return Err("invalid_request");
    }
    url.set_scheme("https").map_err(|_| "invalid_request")?;
    url.set_fragment(None);
    Ok(url)
}

fn post_images(key: &str) -> Result<Vec<Url>> {
    if !feed::valid_key(key) {
        return Err("invalid_request");
    }
    // The public post template shrinks some bare images on mobile. The author
    // feed carries the unmodified body and the exact link targets.
    let url = format!("{HOME}feeds/posts/default/{key}?alt=json");
    let response: Value = serde_json::from_str(&port::get(&url)?).map_err(|_| "parse_error")?;
    let entry = &response["entry"];
    if feed::entry_key(entry) != Some(key) {
        return Err("parse_error");
    }
    let html = entry["content"]["$t"].as_str().ok_or("parse_error")?;
    let body = Node::parse(html)?;
    let mut originals = BTreeMap::new();
    for link in body.all("a[href]")? {
        if let Some(preview) = link.one("a[href] > img[src]") {
            let href = link.attr("href")?;
            if let Ok(image) = resolve_image(&href) {
                originals.insert(preview.attr("src")?, image);
            }
        }
    }
    let mut images = Vec::new();
    let mut seen = BTreeSet::new();
    // Iterate the actual image nodes to keep a bare img in position among linked originals.
    for img in body.all("img[src]")? {
        let src = img.attr("src")?;
        if let Some(image) = originals
            .get(&src)
            .cloned()
            .or_else(|| resolve_image(&src).ok())
        {
            if seen.insert(image.clone()) {
                images.push(image);
            }
        }
    }
    if images.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(images)
}

fn detail_cover() -> Result<Url> {
    post_images(FIRST_POST)?
        .into_iter()
        .next()
        .ok_or("chapter_unavailable")
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    require_work(args)?;
    let start = match cursor(args)? {
        None => 1,
        Some(cursor) => cursor
            .parse::<usize>()
            .ok()
            .filter(|start| *start > 1 && (start - 1) % BATCH == 0)
            .ok_or("invalid_request")?,
    };
    let url = format!("{HOME}feeds/posts/default?alt=json&max-results={BATCH}&start-index={start}");
    let feed = feed::parse(&port::get(&url)?, start).ok_or("parse_error")?;
    let mut catalog = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    for post in &feed.posts {
        let id = format!("{CHAPTER_PREFIX}{}", post.key);
        let mut chapter = Chapter::new(id.as_bytes(), WORK_ID.as_bytes(), post.title.as_bytes());
        chapter.url = Some(post.url.as_str().as_bytes());
        chapter.language = Some(LANGUAGE.as_bytes());
        chapter.published_at = post.published.as_deref().map(str::as_bytes);
        catalog
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: b"banco-de-tiras",
                    position: post.position as u64,
                },
            )
            .map_err(port::chapter_error)?;
    }
    let next = feed.next.map(|next| format!("{next}"));
    let page = next.as_deref().map_or(ChapterPage::Complete, |next| {
        ChapterPage::NextCursor(next.as_bytes())
    });
    catalog.finish(page).map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let key = chapter_key(&input["args"])?;
            let id = format!("{CHAPTER_PREFIX}{key}");
            let pages: Vec<_> = post_images(key)?
                .into_iter()
                .enumerate()
                .map(|(index, image)| port::page(index, &id, image))
                .collect();
            Ok(json!({"pages": pages}))
        }),
    )
}

koma_source_sdk::koma_source_exports!("sofiaeotto_pt_br", typed_chapters, chapter_failure);
