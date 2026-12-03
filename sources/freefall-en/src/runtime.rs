use super::catalogue::*;
use alloc::{format, string::String, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    host,
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use serde_json::{json, Value};
use url::Url;

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
use port::{Node, Result};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const SITE: &str = "https://freefall.purrsia.com/";
const RATING: &str = "suggestive";
const DESCRIPTION: &str = "Freefall is an English-language science fiction strip that Mark Stanley began publishing in 1998. It follows a spaceship crew that includes Florence, a wolf engineer, Sam, an alien, and Helix, a robot.";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.purrsia.freefall.en.koma",
    name: "Freefall",
    language: "en",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    filters: false,
    home: false,
    settings: false,
    credentials: false,
    image_request: false,
};

koma_source_sdk::koma_source_buffers! {
    payload: 64 * 1024,
    http_out: 640 * 1024,
    body: 416 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();
koma_source_sdk::koma_source_exports!("freefall_en", typed_chapters, chapter_failure);

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let catalog = Catalog::from_metadata(include_bytes!("../metadata.json"))
            .map_err(|_| "internal_error")?;
        let mut label = [0; 128];
        let name = catalog.text(
            &Context::from_request(request), "listing.popular", "Comics", &mut label,
        ).map_err(|_| "internal_error")?;
        Ok(json!({"listings":[{"id":"popular","name":name,"supportsPaging":false,"supportsFilters":false}]}))
    }))
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).map(|input| {
            let args = &input["args"];
            browse(args, args["query"].as_str().unwrap_or(""), request)
        }),
    )
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("popular") {
                return Err("invalid_request");
            }
            Ok(browse(args, "", request))
        }),
    )
}

use alloc::{collections::BTreeMap, vec};
use koma_source_sdk::{
    chapters::ChapterNumber,
    http::{CallError, Client, Request, RequireSuccess},
    source_protocol,
};

const WORK: &str = "manga:freefall";
const ARCHIVE: &str = "https://freefall.purrsia.com/fcdex.htm";
const HOME: &str = "https://freefall.purrsia.com/default.htm";
const STORY: &str = "https://freefall.purrsia.com/archives/newarc.htm";
const COVER: &str = "https://freefall.purrsia.com/ff100/fv00001.gif";
const PAGE_LIMIT: usize = 100;

fn manga() -> Value {
    json!({"id":WORK,"title":"Freefall","language":"en","contentRating":RATING,
        "authors":["Mark Stanley"],"artists":["Mark Stanley"],"status":"ongoing",
        "cover":{"kind":"url","url":COVER},
        "links":[{"kind":"source","url":STORY},{"kind":"homepage","url":HOME}]})
}

fn browse(args: &Value, query: &str, _: &[u8]) -> Value {
    let matches =
        args["page"]["cursor"].is_null() && "freefall".contains(&query.trim().to_lowercase());
    port::items(if matches { vec![manga()] } else { Vec::new() }, None)
}

fn work(args: &Value) -> Result<()> {
    (args["mangaId"].as_str() == Some(WORK))
        .then_some(())
        .ok_or("invalid_request")
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            work(&input["args"])?;
            let mut manga = manga();
            manga["description"] = json!(DESCRIPTION);
            Ok(json!({"manga":manga}))
        }),
    )
}

fn site_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw)?;
    if url.host_str() != Some("freefall.purrsia.com") || url.port().is_some() {
        return Err("parse_error");
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn document(url: &str, request: &[u8]) -> Result<String> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    let binary = source_protocol::feature(request, b"source_http_bytes_v1");
    let query = serde_json::to_vec(&json!({
        "version":1, "method":"GET", "url":url, "headers":{"Accept":"text/html"},
        "responseKind":if binary {"bodyBytes"} else {"bodyText"}, "timeoutMs":15000,
    }))
    .map_err(|_| "internal_error")?;
    let response = Client::<CallError>::new(&[&RequireSuccess])
        .send(Request::from_json(&query), http_out())
        .map_err(|error| match error {
            CallError::Rejected(code) => code,
            _ => "network_error",
        })?;
    let bytes = body_buf();
    // A binary envelope can contain an empty bodyText alongside bodyBase64.
    let len = if binary && source_protocol::direct(response.as_json(), b"bodyBase64")?.is_some() {
        response.body_bytes_into(bytes)?
    } else {
        response.body_text(bytes)?.ok_or("parse_error")?.len()
    };
    Ok(decode_html(&bytes[..len]).into_owned())
}

fn strip_image(
    doc: &Node,
    document_url: &str,
    expected: u32,
    variant: Option<Variant>,
) -> Result<Option<Url>> {
    let title = doc.require("title")?.text()?;
    let title = title_number(&title);
    if title.is_some_and(|number| number != expected)
        || (document_url == HOME && title != Some(expected))
    {
        return Ok(None);
    }
    for image in doc.all("body img[src]")? {
        let raw = image.attr("src")?;
        let Ok(url) = site_url(document_url, &raw) else {
            continue;
        };
        if let Some((actual, number)) = url.path().rsplit('/').next().and_then(image_number) {
            if number == expected && variant.is_none_or(|wanted| actual == wanted) {
                return Ok(Some(url));
            }
        }
    }
    Ok(None)
}

fn archive(request: &[u8]) -> Result<(u32, Vec<Entry>)> {
    let html = document(ARCHIVE, request)?;
    let doc = Node::parse(&html)?;
    let mut entries = BTreeMap::new();
    // The index uses flat anchors. Partition by the first two digits to
    // stay comfortably within the host selection limit as the strip grows.
    for prefix in 0..100 {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let (gray, color) = (format!("/fv{prefix:02}"), format!("/fc{prefix:02}"));
        if !html.contains(&gray) && !html.contains(&color) {
            continue;
        }
        let selector = format!("a[href*='{gray}'][href$='.htm'], a[href*='{color}'][href$='.htm']");
        for link in doc.all(&selector)? {
            let url = site_url(ARCHIVE, &link.attr_bounded("href", 256)?)?;
            let entry = Entry::from_path(url.path()).ok_or("parse_error")?;
            entries.entry(entry.number).or_insert(entry);
        }
    }
    let archived_max = *entries.last_key_value().ok_or("parse_error")?.0;
    let home = Node::parse(&document(HOME, request)?)?;
    let latest = title_number(&home.require("title")?.text()?).ok_or("parse_error")?;
    if latest > archived_max {
        let image = strip_image(&home, HOME, latest, None)?.ok_or("parse_error")?;
        let (variant, _) = image
            .path()
            .rsplit('/')
            .next()
            .and_then(image_number)
            .ok_or("parse_error")?;
        entries.insert(
            latest,
            Entry {
                number: latest,
                folder: 0,
                variant,
            },
        );
    }
    Ok((archived_max.max(latest), entries.into_values().collect()))
}

fn run_get_chapters(request: &[u8]) -> ChapterResult<'static, &'static str> {
    let input = port::input(request)?;
    let args = &input["args"];
    work(args)?;
    let limit = args["page"]["limit"]
        .as_u64()
        .unwrap_or(PAGE_LIMIT as u64)
        .clamp(1, PAGE_LIMIT as u64) as usize;
    // Persist the snapshot upper bound and only the unread suffix. Nothing on
    // the continuation path depends on the lifetime of the WASM instance.
    let (upper, entries) = match &args["page"]["cursor"] {
        Value::Null => archive(request)?,
        Value::String(cursor) => decode_cursor(cursor)?,
        _ => return Err("invalid_request"),
    };
    let mut writer = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    for entry in entries.iter().take(limit) {
        let number = entry.number;
        let id = format!("chapter:freefall:{number:05}");
        let title = format!("#{number}");
        let url = format!("{SITE}{}", entry.path());
        let mut chapter = Chapter::new(id.as_bytes(), WORK.as_bytes(), title.as_bytes());
        chapter.chapter_number = Some(ChapterNumber::Integer(number as usize));
        chapter.language = Some(b"en");
        chapter.page_count = Some(1);
        chapter.url = Some(url.as_bytes());
        writer
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: b"freefall",
                    position: u64::from(number - 1),
                },
            )
            .map_err(port::chapter_error)?;
    }
    if entries.len() <= limit {
        return writer
            .finish(ChapterPage::Complete)
            .map_err(port::chapter_error);
    }
    let next = encode_cursor(upper, &entries[limit..])?;
    writer
        .finish(ChapterPage::NextCursor(next.as_bytes()))
        .map_err(port::chapter_error)
}

fn read_strip(number: u32, request: &[u8]) -> Result<Url> {
    let preferred = Entry::archived_route(number);
    let numbered = format!("{SITE}{}", preferred.path());
    match document(&numbered, request) {
        Ok(html) => {
            if let Some(image) = strip_image(
                &Node::parse(&html)?,
                &numbered,
                number,
                Some(preferred.variant),
            )? {
                return Ok(image);
            }
        }
        Err("not_found") => {}
        Err(code) => return Err(code),
    }

    // A strip may be listed on the current page before its numbered
    // document exists. Re-check both identities on every temporary read.
    let home = Node::parse(&document(HOME, request)?)?;
    strip_image(&home, HOME, number, None)?.ok_or("strip_between_updates")
}

fn run_get_pages(request: &[u8]) -> u32 {
    let result = port::input(request).and_then(|input| {
        let args = &input["args"];
        if args.get("mangaId").is_some() {
            work(args)?;
        }
        let id = args["chapterId"].as_str().ok_or("invalid_request")?;
        let number = id
            .strip_prefix("chapter:freefall:")
            .filter(|value| value.len() == 5)
            .and_then(number)
            .ok_or("invalid_request")?;
        Ok(json!({"pages":[port::page(0,id,read_strip(number, request)?)]}))
    });
    if result == Err("strip_between_updates") {
        return write_error("get_pages", "chapter_unavailable",
            "This strip is no longer on the homepage and its numbered archive page is unavailable. Please try again after the archive updates.");
    }
    port::write_result("get_pages", result)
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = site_url(SITE, raw)?;
            if url
                .path()
                .rsplit('/')
                .next()
                .and_then(image_number)
                .is_none()
            {
                return Err("invalid_request");
            }
            Ok(json!({"url":url.as_str(),"headers":{}}))
        }),
    )
}
