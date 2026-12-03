use super::{
    description::{DESCRIPTION, METADATA},
    image::{self, SITE, SITE_HOST},
    wp_cursor::{wp_date, Cursor, WP_PAGE_SIZE},
};
use alloc::{collections::BTreeSet, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    runtime::unix_time_ms,
    source::SourceInfo,
};
use serde::Deserialize;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../wordpress_rest_pages.rs"]
mod wordpress;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.umsabadoqualquer.pt-br.koma",
    name: "Um Sábado Qualquer",
    language: "pt-BR",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
const AUTHOR: &str = "Carlos Ruas";
const SEARCH_AUTHOR: bool = true;

include!("../../fixed_comic_catalogue.rs");
koma_source_sdk::koma_source_exports!("umsabadoqualquer_pt_br", typed_chapters, chapter_failure);

const WORKS: &[Work] = &[
    Work {
        key: "um-sabado-qualquer",
        title: "Um Sábado Qualquer",
        url: "https://www.umsabadoqualquer.com/tirinhas/um-sabado-qualquer/",
        cover:
            "https://www.umsabadoqualquer.com/wp-content/uploads/2020/08/marca-com-personagens.jpg",
        description: || {
            Ok("Deus começa a criar o mundo, e Carlos Ruas põe Adão, Eva, Darwin e outras figuras para complicar a história.".into())
        },
    },
    Work {
        key: "caes-e-gatos",
        title: "Cães e Gatos",
        url: "https://www.umsabadoqualquer.com/tirinhas/caes-e-gatos/",
        cover: "https://www.umsabadoqualquer.com/wp-content/uploads/2024/02/495-e1707512959569.png",
        description: || {
            Ok(
                "Carlos Ruas encontra humor na convivência entre cães, gatos e seus humanos."
                    .into(),
            )
        },
    },
    Work {
        key: "mundo-avesso",
        title: "Mundo Avesso",
        url: "https://www.umsabadoqualquer.com/tirinhas/mundo-avesso/",
        cover: "https://www.umsabadoqualquer.com/wp-content/uploads/2025/03/4423.png",
        description: || {
            Ok("Carlos Ruas vira a lógica do cotidiano do avesso em tirinhas com finais inesperados.".into())
        },
    },
];

const FIELDS: &str = "id,link,date,date_gmt,title,content";
const ANIMATION: u32 = 140;
const PETS: u32 = 150;
const REVERSE: u32 = 132;

#[derive(Deserialize)]
struct Post {
    id: u32,
    link: String,
    date: String,
    date_gmt: Option<String>,
    title: wordpress::Rendered,
    content: wordpress::Rendered,
}

fn scope(work: &Work) -> String {
    match work.key {
        "caes-e-gatos" => format!("categories={PETS}"),
        "mundo-avesso" => format!("categories={REVERSE}"),
        _ => format!("categories_exclude={PETS},{REVERSE},{ANIMATION}"),
    }
}

fn image_request_url(raw: &str) -> Result<Url> {
    image::original(raw).ok_or("invalid_request")
}

fn image_headers(_: &Url) -> Value {
    json!({})
}

fn post_url(link: &str) -> Result<Url> {
    let mut url = port::absolute(SITE, link)?;
    if !matches!(url.host_str(), Some(SITE_HOST | "umsabadoqualquer.com"))
        || url.port().is_some()
        || url.path() == "/"
    {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn images(post: &Post) -> Result<Vec<Url>> {
    let html = &post.content.rendered;
    // These old untitled posts are navigation/store banners. Other untitled
    // posts include actual strips and still use their original identities.
    if matches!(post.id, 9074 | 9081 | 9094 | 9778 | 10158) || !html.contains("<img") {
        return Ok(Vec::new());
    }
    let doc = Node::parse(html)?;
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();
    for node in doc.all("img")? {
        let url = ["data-orig-file", "data-lazy-src", "data-src", "src"]
            .into_iter()
            .find_map(|name| node.attr(name).ok().and_then(|raw| image::original(&raw)));
        if let Some(url) = url {
            if seen.insert(url.clone()) {
                pages.push(url);
            }
        }
    }
    Ok(pages)
}

fn title(raw: &str) -> Result<String> {
    if raw.contains(['&', '<']) {
        return Node::parse(&format!("<div id=title>{raw}</div>"))?
            .require("#title")?
            .text();
    }
    Ok(raw.trim().into())
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    let work = find_work(&args["mangaId"])?;
    let filter = scope(work);
    let mut cursor = match &args["page"]["cursor"] {
        Value::Null => {
            // WordPress evaluates 'before' against its local wall clock.
            // Carry the snapshot across calls so a newly published post does
            // not move a partially consumed page.
            let now = unix_time_ms().map_err(|_| "internal_error")? / 1000;
            Cursor::first(now.checked_sub(3 * 3600).ok_or("internal_error")?)
        }
        Value::String(token) => Cursor::decode(token, work.key).ok_or("invalid_request")?,
        _ => return Err("invalid_request"),
    };
    let before = wp_date(cursor.cutoff);
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(WP_PAGE_SIZE as u64)
        .clamp(1, WP_PAGE_SIZE as u64) as usize;
    let manga = work.id();
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    let mut written = 0;
    let next = loop {
        let url = format!("{SITE}wp-json/wp/v2/posts?{filter}&per_page={WP_PAGE_SIZE}&page={}&orderby=date&order=asc&before={before}&_fields={FIELDS}", cursor.page);
        let posts: Vec<Post> = wordpress::page(&url, cursor.page)?;
        if posts.len() > WP_PAGE_SIZE || cursor.offset > posts.len() {
            return Err("parse_error");
        }
        // Resume at the raw post offset. Removing text/video entries cannot
        // shift the reading positions or affect a partially consumed batch.
        for post in &posts[cursor.offset..] {
            let position = cursor.position();
            cursor.offset += 1;
            let pages = images(post)?;
            if pages.is_empty() {
                continue;
            }
            let title = title(&post.title.rendered)?;
            if post.id == 0 {
                return Err("parse_error");
            }
            let id = format!("chapter:{}:{}", work.key, post.id);
            let url = post_url(&post.link)?;
            let utc = post.date_gmt.as_deref().map(|value| format!("{value}Z"));
            let mut chapter = Chapter::new(id.as_bytes(), manga.as_bytes(), title.as_bytes());
            chapter.url = Some(url.as_str().as_bytes());
            chapter.language = Some(b"pt-BR");
            chapter.published_at = Some(utc.as_deref().unwrap_or(&post.date).as_bytes());
            chapter.page_count = Some(pages.len());
            writer
                .push(
                    chapter,
                    ChapterPlacement::InGroup {
                        group: work.key.as_bytes(),
                        position,
                    },
                )
                .map_err(port::chapter_error)?;
            written += 1;
            if written == limit {
                break;
            }
        }
        if cursor.offset < posts.len() {
            break Some(cursor.encode(work.key));
        }
        if posts.len() < WP_PAGE_SIZE {
            break None;
        }
        cursor.next_page().ok_or("parse_error")?;
        if written == limit {
            break Some(cursor.encode(work.key));
        }
    };
    writer
        .finish(next.as_deref().map_or(ChapterPage::Complete, |value| {
            ChapterPage::NextCursor(value.as_bytes())
        }))
        .map_err(port::chapter_error)
}

fn run_get_pages(request: &[u8]) -> u32 {
    port::write_result(
        "get_pages",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            let (work, entry) = work_for_chapter(args)?;
            let post = entry
                .parse::<u32>()
                .ok()
                .filter(|id| {
                    *id > 0
                        && !entry.starts_with('0')
                        && entry.bytes().all(|byte| byte.is_ascii_digit())
                })
                .ok_or("invalid_request")?;
            // Query with the same category constraint used by the chapter catalog.
            let url = format!(
                "{SITE}wp-json/wp/v2/posts?{}&include={post}&_fields={FIELDS}",
                scope(work)
            );
            let posts: Vec<Post> = wordpress::page(&url, 1)?;
            let post = posts
                .first()
                .filter(|entry| entry.id == post)
                .ok_or("chapter_unavailable")?;
            let chapter = args["chapterId"].as_str().ok_or("invalid_request")?;
            let pages: Vec<_> = images(post)?
                .into_iter()
                .enumerate()
                .map(|(index, url)| port::page(index, chapter, url))
                .collect();
            if pages.is_empty() {
                return Err("chapter_unavailable");
            }
            Ok(json!({"pages":pages}))
        }),
    )
}
