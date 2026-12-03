use alloc::vec::Vec;
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    host,
    runtime::unix_time_ms,
};
use serde::Deserialize;

fn document(url: &str) -> Result<Node> {
    Node::parse(&port::request(
        url,
        "GET",
        json!({"Accept":"text/html","User-Agent":BROWSER_AGENT}),
        None,
    )?)
}

#[derive(Deserialize)]
struct Post {
    id: u32,
    link: String,
    date: String,
    title: RenderedTitle,
}

#[derive(Deserialize)]
struct RenderedTitle {
    rendered: String,
}

fn article_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw)?;
    if url.host_str() != Some(SITE_HOST) || url.port().is_some() {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn plain_title(raw: &str) -> Result<String> {
    if raw.contains(['&', '<']) {
        // WordPress REST title.rendered includes HTML entity references.
        return Node::parse(&format!("<div id=title>{raw}</div>"))?
            .require("#title")?
            .text();
    }
    Ok(raw.into())
}

fn archive_page(category: u32, cursor: Cursor) -> Result<Vec<Post>> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    let before = wp_date(cursor.cutoff);
    let url = format!("{SITE}wp-json/wp/v2/posts?categories={category}&per_page={WP_PAGE_SIZE}&page={}&orderby=date&order=asc&before={before}&_fields=id%2Clink%2Cdate%2Ctitle", cursor.page);
    let envelope = json!({
        "version":1, "method":"GET", "url":url, "headers":{"Accept":"application/json","User-Agent":BROWSER_AGENT},
        "responseKind":"bodyText", "timeoutMs":15000,
    });
    let envelope = serde_json::to_vec(&envelope).map_err(|_| "internal_error")?;
    let len = host::http_request(&envelope, http_out()).map_err(|_| "network_error")?;
    let response = &http_out()[..len];
    if cursor.page > 1
        && cursor.offset == 0
        && source_protocol::direct(response, b"status").ok().flatten() == Some(b"400")
        && source_protocol::direct(response, b"ok").ok().flatten() == Some(b"true")
    {
        // Standard WordPress sends this specific error for the extra page when
        // the last page was exactly full. Other 400s still surface as errors.
        let raw = source_protocol::text(response, b"bodyText", body_buf())
            .map_err(|_| "network_error")?;
        if let Some(body) = raw {
            if source_protocol::raw_string(body, b"code").ok().flatten()
                == Some(b"rest_post_invalid_page_number")
            {
                return Ok(Vec::new());
            }
        }
    }
    let length = source_protocol::body(response, body_buf())?;
    let posts: Vec<Post> =
        serde_json::from_slice(&body_buf()[..length]).map_err(|_| "parse_error")?;
    if posts.len() > WP_PAGE_SIZE {
        return Err("parse_error");
    }
    Ok(posts)
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    let work = find_work(&args["mangaId"])?;
    let (category, _) = work_category(work);
    let mut cursor = match &args["page"]["cursor"] {
        Value::Null => {
            // The WordPress query compares site-local post dates. Freeze the
            // site's verified wall-clock cutoff once, then carry it across calls.
            let now = unix_time_ms().map_err(|_| "internal_error")? / 1000;
            Cursor::first(
                now.checked_sub(WP_UTC_OFFSET_SECONDS)
                    .ok_or("internal_error")?,
            )
        }
        Value::String(token) => Cursor::decode(token, work.key).ok_or("invalid_request")?,
        _ => return Err("invalid_request"),
    };
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(WP_PAGE_SIZE as u64)
        .clamp(1, WP_PAGE_SIZE as u64) as usize;
    let id = work.id();
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    let mut written = 0;
    // Resume by raw WordPress offset. Exclusions leave positions intact and
    // do not change where a different host instance resumes its scan.
    let next = loop {
        let posts = archive_page(category, cursor)?;
        if cursor.offset > posts.len() {
            return Err("parse_error");
        }
        for post in &posts[cursor.offset..] {
            let position = cursor.position();
            cursor.offset += 1;
            if omit_post(post.id) {
                continue;
            }
            let url = article_url(SITE, &post.link)?;
            let title = plain_title(&post.title.rendered)?;
            if post.id == 0 || title.trim().is_empty() {
                return Err("parse_error");
            }
            let chapter_id = format!("chapter:{}:{}", work.key, post.id);
            let mut chapter = Chapter::new(chapter_id.as_bytes(), id.as_bytes(), title.as_bytes());
            chapter.url = Some(url.as_str().as_bytes());
            chapter.language = Some(b"pt-BR");
            chapter.published_at = Some(post.date.as_bytes());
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
        .finish(next.as_ref().map_or(ChapterPage::Complete, |token| {
            ChapterPage::NextCursor(token.as_bytes())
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
                .filter(|id| *id > 0)
                .ok_or("invalid_request")?;
            if omit_post(post) {
                return Err("chapter_unavailable");
            }
            let doc = document(&format!("{SITE}?p={post}"))?;
            let canonical = doc.require("link[rel=canonical][href]")?.attr("href")?;
            let canonical = article_url(SITE, &canonical)?;
            let (_, category) = work_category(work);
            let article = doc
                .one(&format!("article#post-{post}.category-{category}"))
                .ok_or("chapter_unavailable")?;
            let body = article.require(ENTRY_SELECTOR)?;
            let id = args["chapterId"].as_str().ok_or("invalid_request")?;
            let mut pages = Vec::new();
            for image in body.all("img[src]")? {
                let raw = image.attr("src")?;
                if let Some(url) = comic_image(canonical.as_str(), &raw, post)? {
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
