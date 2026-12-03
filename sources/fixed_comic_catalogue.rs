// Shared ABI for author sites with a finite, explicitly selected work catalogue.
use alloc::{format, string::String};
use koma_source_sdk::{
    localization::Catalog, runtime::Context, source::SourceCapabilities, source_protocol,
};
use port::{Node, Result};
use serde_json::{json, Value};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
use url::Url;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const BROWSER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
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
    image_request: true,
};

koma_source_sdk::koma_source_buffers! {
    payload: 128 * 1024,
    http_out: 768 * 1024,
    body: 384 * 1024,
    http_req: 4096,
    scratch: 4096,
}
koma_source_sdk::koma_source_helpers!();

struct Work {
    key: &'static str,
    title: &'static str,
    url: &'static str,
    cover: &'static str,
    description: fn() -> Result<String>,
}

impl Work {
    fn id(&self) -> String {
        format!("manga:{}", self.key)
    }

    fn item(&self, request: &[u8]) -> Result<Value> {
        let mut cover = json!({"kind":"url","url":self.cover});
        // Old hosts obtain the same headers via get_image_request.
        if source_protocol::feature(request, b"source_public_cover_user_agent_v1") {
            cover["headers"] =
                image_headers(&Url::parse(self.cover).map_err(|_| "internal_error")?);
        }
        Ok(json!({
            "id":self.id(), "title":self.title, "language":SOURCE_INFO.language,
            "contentRating":SOURCE_INFO.content_rating, "authors":[AUTHOR], "artists":[AUTHOR],
            "cover":cover, "links":[{"kind":"source","url":self.url}]
        }))
    }
}

fn search_key(text: &str) -> String {
    text.trim()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn find_work(id: &Value) -> Result<&'static Work> {
    let key = id
        .as_str()
        .and_then(|id| id.strip_prefix("manga:"))
        .ok_or("invalid_request")?;
    WORKS
        .iter()
        .find(|work| work.key == key)
        .ok_or("invalid_request")
}

fn work_for_chapter(args: &Value) -> Result<(&'static Work, &str)> {
    let (key, entry) = args["chapterId"]
        .as_str()
        .and_then(|id| id.strip_prefix("chapter:"))
        .and_then(|id| id.split_once(':'))
        .ok_or("invalid_request")?;
    let work = WORKS
        .iter()
        .find(|work| work.key == key)
        .ok_or("invalid_request")?;
    if let Some(id) = args.get("mangaId") {
        if find_work(id)?.key != work.key {
            return Err("invalid_request");
        }
    }
    Ok((work, entry))
}

fn browse(args: &Value, query: &str, request: &[u8]) -> Result<Value> {
    let query = search_key(query);
    let mut entries = alloc::vec::Vec::new();
    if args["page"]["cursor"].is_null() {
        for work in WORKS {
            if search_key(work.title).contains(&query)
                || (SEARCH_AUTHOR && search_key(AUTHOR).contains(&query))
            {
                entries.push(work.item(request)?);
            }
        }
    }
    Ok(port::items(entries, None))
}

fn run_get_listings(request: &[u8]) -> u32 {
    port::write_result("get_listings", port::input(request).and_then(|_| {
        let catalog = Catalog::from_metadata(METADATA).map_err(|_| "internal_error")?;
        let mut label = [0; 128];
        let name = catalog.text(
            &Context::from_request(request), "listing.popular", "Comics", &mut label,
        ).map_err(|_| "internal_error")?;
        Ok(json!({"listings":[{"id":"popular","name":name,"supportsPaging":false,"supportsFilters":false}]}))
    }))
}

fn run_get_filters(_: &[u8]) -> u32 {
    port::write_result(
        "get_filters",
        Ok(json!({"filters":[],"useSearchForFilters":false})),
    )
}

fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "unsupported", "No dedicated home.")
}

fn run_get_settings(_: &[u8]) -> u32 {
    write_error("get_settings", "unsupported", "No source settings.")
}

fn run_get_manga_list(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga_list",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            if args["listingId"].as_str() != Some("popular") {
                return Err("invalid_request");
            }
            browse(args, "", request)
        }),
    )
}

fn run_search(request: &[u8]) -> u32 {
    port::write_result(
        "search",
        port::input(request).and_then(|input| {
            let args = &input["args"];
            browse(args, args["query"].as_str().unwrap_or(""), request)
        }),
    )
}

fn run_get_manga(request: &[u8]) -> u32 {
    port::write_result(
        "get_manga",
        port::input(request).and_then(|input| {
            let work = find_work(&input["args"]["mangaId"])?;
            let mut item = work.item(request)?;
            item["description"] = json!((work.description)()?);
            Ok(json!({"manga":item}))
        }),
    )
}

fn run_get_image_request(request: &[u8]) -> u32 {
    port::write_result(
        "get_image_request",
        port::input(request).and_then(|input| {
            let raw = input["args"]["url"].as_str().ok_or("invalid_request")?;
            let url = image_request_url(raw).map_err(|_| "invalid_request")?;
            Ok(json!({"url":url.as_str(),"headers":image_headers(&url)}))
        }),
    )
}

fn chapter_failure(code: &str) -> u32 {
    port::write_failure("get_chapters", code)
}
