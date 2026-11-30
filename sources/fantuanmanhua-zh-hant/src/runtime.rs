extern crate alloc;
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, GroupedChapters},
    localization::Catalog,
    runtime::Context,
    source::{SourceCapabilities, SourceInfo},
};
use serde_json::{json, Value};
use url::Url;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port_support;
use port_support::{Node, Result};
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    home: false,
    filters: HAS_FILTERS,
    settings: HAS_SETTINGS,
    credentials: false,
    image_request: true,
};
koma_source_sdk::koma_source_buffers! {payload:1024*1024,http_out:6*1024*1024,body:5*1024*1024,http_req:16384,scratch:16384,}
koma_source_sdk::koma_source_helpers!();
fn label(r: &[u8], key: &str) -> Result<String> {
    let mut b = [0; 2048];
    Catalog::from_metadata(METADATA)
        .map_err(|_| "internal_error")?
        .text(&Context::from_request(r), key, key, &mut b)
        .map(String::from)
        .map_err(|_| "internal_error")
}
fn fail(r: &[u8], op: &str, c: &str) -> u32 {
    let msg = label(r, &format!("error.{c}")).unwrap_or_else(|_| String::from("Unavailable"));
    write_error(op, c, &msg)
}
fn out(r: &[u8], op: &str, v: Result<Value>) -> u32 {
    match v {
        Ok(v) => match serde_json::to_vec(&v) {
            Ok(b) if b.len() <= payload_buf().len() => {
                payload_buf()[..b.len()].copy_from_slice(&b);
                write_success_payload(op, b.len())
            }
            _ => fail(r, op, "result_too_large"),
        },
        Err(c) => fail(r, op, c),
    }
}
fn input(r: &[u8]) -> Result<Value> {
    port_support::input(r)
}
fn pg(v: &Value) -> Result<usize> {
    match &v["args"]["page"]["cursor"] {
        Value::Null => Ok(1),
        x => x
            .as_str()
            .and_then(|s| s.parse().ok())
            .filter(|n| *n > 0 && *n < 20000)
            .ok_or("invalid_request"),
    }
}
fn args_id<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v["args"][k]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() < 4096)
        .ok_or("invalid_request")
}
fn http(u: &str) -> Result<String> {
    // Production 1.5.5 has no response headers. Only status/bodyText are used.
    let headers = json!({"Accept":"text/html,application/json","Referer":format!("{BASE}/"),"User-Agent":CLIENT});
    match port_support::request(u, "GET", headers.clone(), None) {
        Err("network_error") => port_support::request(u, "GET", headers, None),
        x => x,
    }
}
fn image_url(s: &str) -> Result<Url> {
    let u = Url::parse(s).map_err(|_| "invalid_request")?;
    if u.scheme() != "https"
        || u.port().is_some()
        || u.username() != ""
        || u.password().is_some()
        || !allowed_image_host(u.host_str().unwrap_or(""))
    {
        return Err("invalid_request");
    };
    Ok(u)
}
fn cover(s: &str) -> Value {
    match image_url(s) {
        Ok(u) if u.fragment().is_none() => {
            json!({"kind":"url","url":u.as_str(),"headers":image_headers()})
        }
        _ => json!({"kind":"none"}),
    }
}
fn item(id: &str, title: &str, image: &str) -> Value {
    json!({"id":id,"title":title,"cover":cover(image),"authors":[],"tags":[],"status":"unknown","language":LANG,"contentRating":RATING})
}
fn list_out(xs: Vec<Value>, next: Option<usize>) -> Value {
    // Never trigger BrowseViewModel's synchronous empty-page auto-pagination.
    let next = if xs.is_empty() { None } else { next };
    port_support::items(xs, next)
}
fn page_value(chapter: &str, key: &str, index: usize, url: &str) -> Value {
    json!({"id":format!("{chapter}:{key}"),"index":index,"image":{"kind":"url","url":url}})
}
struct C {
    id: String,
    title: String,
    url: String,
    order: usize,
    count: Option<usize>,
}
fn order_setting(r: &[u8]) -> Result<Value> {
    Ok(
        json!({"id":ORDER_KEY,"kind":"select","name":label(r,"setting.chapter_order")?,"default":"asc","options":[{"value":"asc","label":label(r,"sort.asc")?},{"value":"desc","label":label(r,"sort.desc")?}]}),
    )
}
fn settings(r: &[u8]) -> Result<Value> {
    let xs = if HAS_SETTINGS {
        vec![order_setting(r)?]
    } else {
        vec![]
    };
    Ok(json!({"settings":xs}))
}
fn run_get_listings(r: &[u8]) -> u32 {
    out(r, "get_listings", input(r).and_then(|_| listings(r)))
}
fn run_get_manga_list(r: &[u8]) -> u32 {
    out(
        r,
        "get_manga_list",
        input(r).and_then(|v| browse(&v, false)),
    )
}
fn run_search(r: &[u8]) -> u32 {
    out(r, "search", input(r).and_then(|v| browse(&v, true)))
}
fn run_get_filters(r: &[u8]) -> u32 {
    out(r, "get_filters", input(r).and_then(|_| filters(r)))
}
fn run_get_settings(r: &[u8]) -> u32 {
    out(r, "get_settings", input(r).and_then(|_| settings(r)))
}
fn run_get_manga(r: &[u8]) -> u32 {
    out(
        r,
        "get_manga",
        input(r)
            .and_then(|v| details(&v))
            .map(|m| json!({"manga":m})),
    )
}
fn run_get_pages(r: &[u8]) -> u32 {
    out(
        r,
        "get_pages",
        input(r).and_then(|v| {
            let id = args_id(&v, "chapterId")?;
            let pages = reader(id)?;
            if pages.is_empty() {
                return Err("chapter_unavailable");
            };
            Ok(json!({"chapterId":id,"pages":pages}))
        }),
    )
}
fn run_get_image_request(r: &[u8]) -> u32 {
    out(
        r,
        "get_image_request",
        input(r).and_then(|v| image_request(&v)),
    )
}
fn run_get_home(r: &[u8]) -> u32 {
    fail(r, "get_home", "unsupported")
}
fn chapter_result(r: &[u8]) -> koma_source_sdk::chapters::ChapterResult<'static, &'static str> {
    let v = input(r)?;
    let id = args_id(&v, "mangaId")?;
    let cs = chapters(&v)?;
    let mut out = GroupedChapters::new(payload_buf(), r).map_err(port_support::chapter_error)?;
    for c in cs {
        let mut x = Chapter::new(c.id.as_bytes(), id.as_bytes(), c.title.as_bytes());
        x.language = Some(LANG_BYTES);
        x.url = Some(c.url.as_bytes());
        x.locked = Some(false);
        x.page_count = c.count;
        out.push(
            x,
            ChapterPlacement::InGroup {
                group: b"main",
                position: c.order as u64,
            },
        )
        .map_err(port_support::chapter_error)?;
    }
    out.finish(ChapterPage::Complete)
        .map_err(port_support::chapter_error)
}
fn run_get_chapters(
    r: &[u8],
) -> koma_source_sdk::chapters::ChapterResult<'static, (&'static str, String)> {
    chapter_result(r).map_err(|c| {
        (
            c,
            label(r, &format!("error.{c}")).unwrap_or_else(|_| "Unavailable".into()),
        )
    })
}
fn chapter_failure((code, message): (&str, String)) -> u32 {
    write_error("get_chapters", code, &message)
}

exports!();

fn image_headers() -> Value {
    json!({"Referer":format!("{BASE}/"),"Accept":"image/jpeg,image/png,image/webp,image/gif","User-Agent":CLIENT})
}

fn text(node: &Node, selector: &str) -> String {
    node.one(selector)
        .and_then(|n| n.text().ok())
        .unwrap_or_default()
}
fn attr(node: &Node, selector: &str, attribute: &str) -> String {
    node.one(selector)
        .and_then(|n| n.attr(attribute).ok())
        .unwrap_or_default()
}
fn positive(s: &str) -> Option<u64> {
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u64>()
        .ok()
        .filter(|n| *n != 0 && n.to_string() == s)
}
fn is_picture(u: &Url) -> bool {
    let ext = u
        .path()
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif")
}
fn search_filters(r: &[u8], filters: Vec<Value>) -> Value {
    json!({
        "filters": filters,
        "useSearchForFilters": koma_source_sdk::source_protocol::feature(r, b"source_filter_search_without_query_v1")
    })
}
fn sort_chapters(v: &Value, chapters: &mut [C]) -> Result<()> {
    match v["settings"][ORDER_KEY].as_str().unwrap_or("asc") {
        "asc" => Ok(()),
        "desc" => {
            chapters.reverse();
            Ok(())
        }
        _ => Err("invalid_request"),
    }
}
fn listing(r: &[u8], id: &str, key: &str) -> Result<Value> {
    Ok(json!({"id":id,"name":label(r,key)?,"supportsPaging":true,"supportsFilters":false}))
}
