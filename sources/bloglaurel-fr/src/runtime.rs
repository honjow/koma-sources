use super::catalogue::*;
use koma_source_sdk::source::SourceInfo;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.bloglaurel.fr.koma",
    name: "Le blog de Laurel",
    language: "fr",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "Le blog de Laurel is the personal blog of French cartoonist Laurel, who began publishing it in 2003. Her comics include Comme convenu, about the founding of a video game studio, and Californid, about a French family living in California.",
    content_rating: "suggestive",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
include!("../../fixed_comic_catalogue.rs");

koma_source_sdk::koma_source_exports!("bloglaurel_fr", typed_chapters, chapter_failure);

use alloc::vec::Vec;
use koma_source_sdk::chapters::{
    Chapter, ChapterNumber, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters,
};

const AUTHOR: &str = "Laurel";
const SEARCH_AUTHOR: bool = false;
const WORKS: &[Work] = &[
    Work {
        key: "comme-convenu",
        title: "Comme convenu",
        url: "https://commeconvenu.com/comme-convenu",
        cover: "https://commeconvenu.com/uploads/comme-convenu-1/couverture.jpg",
        description: || {
            Ok("Un couple quitte la France pour monter un studio de jeux vidéo en Californie. Laurel raconte cette aventure à partir de faits réels.".into())
        },
    },
    Work {
        key: "californid",
        title: "Californid",
        url: "https://californid.com/",
        cover: "https://californid.com/uploads/californid-1/couverture.jpg",
        description: || {
            Ok(
                "Laurel raconte le quotidien d’une famille française installée en Californie."
                    .into(),
            )
        },
    },
];

fn image_request_url(raw: &str) -> Result<Url> {
    if !raw.starts_with("https://") {
        return Err("parse_error");
    }
    let url = port::absolute(WORKS[0].url, raw)?;
    if !matches!(url.host_str(), Some("commeconvenu.com" | "californid.com"))
        || url.port().is_some()
        || !url.path().starts_with("/uploads/")
    {
        return Err("parse_error");
    }
    Ok(url)
}

fn image_headers(url: &Url) -> Value {
    json!({
        "User-Agent":BROWSER_AGENT,
        "Accept":"image/avif,image/webp,image/*,*/*;q=0.8",
        "Referer":format!("{}/", url.origin().ascii_serialization()),
    })
}

fn volumes(work: &Work) -> Result<Vec<Volume>> {
    let html = port::request(
        work.url,
        "GET",
        json!({"Accept":"text/html","User-Agent":BROWSER_AGENT}),
        None,
    )?;
    let doc = Node::parse(&html)?;
    let mut volumes = Vec::<Volume>::new();
    for link in doc.all(".book a[onclick]")? {
        let handler = link.attr("onclick")?;
        let Some(symbol) = book_symbol(&handler) else {
            continue;
        };
        let volume = volume(&html, work.key, symbol).ok_or("parse_error")?;
        if volumes.iter().any(|other| other.number == volume.number) {
            return Err("parse_error");
        }
        volumes.push(volume);
    }
    if volumes.is_empty() {
        return Err("parse_error");
    }
    Ok(volumes)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    let work = find_work(&args["mangaId"])?;
    if !args["page"]["cursor"].is_null() {
        return Err("invalid_request");
    }
    let id = work.id();
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    for (position, volume) in volumes(work)?.iter().enumerate() {
        let chapter_id = format!("chapter:{}:{}", work.key, volume.title);
        let title = format!("Tome {}", volume.number);
        let mut chapter = Chapter::new(chapter_id.as_bytes(), id.as_bytes(), title.as_bytes());
        chapter.url = Some(work.url.as_bytes());
        chapter.language = Some(b"fr");
        chapter.volume_number = Some(ChapterNumber::Integer(volume.number));
        chapter.page_count = Some(volume.paths.len());
        writer
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: work.key.as_bytes(),
                    position: position as u64,
                },
            )
            .map_err(port::chapter_error)?;
    }
    writer
        .finish(ChapterPage::Complete)
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let (work, name) = work_for_chapter(args)?;
            let volume = volumes(work)?
                .into_iter()
                .find(|volume| volume.title == name)
                .ok_or("chapter_unavailable")?;
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            // The official gallery defaults to .jpg; its optional Retina variant
            // is a second URL for the same page. Use the standard edition throughout.
            let pages = volume
                .paths
                .iter()
                .enumerate()
                .map(|(index, path)| {
                    let image = port::absolute(work.url, &format!("{path}.jpg"))?;
                    Ok(port::page(index, id, image))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(json!({"pages":pages}))
        }),
    )
}
