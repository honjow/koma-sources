#![no_std]

extern crate alloc;
extern crate koma_source_sdk;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
#[path = "../strict_json.rs"]
mod strict_json;
mod browse;
mod recommendations;
mod session;
mod comments;
mod localization;
koma_source_sdk::koma_source_comments_export!(comments::run);

use koma_source_sdk::host::{http_request, log_info};
use koma_source_sdk::json_utils::{
    append_json_escaped, append_json_unescaped_then_escaped, contains_bytes, extract_json_number,
    extract_json_string, find_subslice, write_bytes, write_usize, JsonArrayIter, json_object_member,
};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use koma_source_sdk::{build_post_request, parse_status_code};

const BASE: &[u8] = b"https://komiic.com";
const MIRROR: &[u8] = b"https://komiic.cc";
const IMAGE_BASE: &[u8] = b"https://komiic.com/api/image/";
const MIRROR_IMAGE_BASE: &[u8] = b"https://komiic.cc/api/image/";
// Explicit selection retains the old default, source homepage and chapter/page identities.
fn selected_base(req: &[u8]) -> &'static [u8] {
    match json_object_member(req, b"settings").and_then(|s| extract_json_string(s, b"preferredMirror")) {
        Some(b"https://komiic.cc") => MIRROR,
        _ => BASE,
    }
}
koma_source_sdk::koma_source_buffers! {
    payload: 1024 * 1024,
    http_out: 2 * 1024 * 1024,
    body: 2 * 1024 * 1024,
    http_req: 64 * 1024,
    scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();
const JSON_BUF_CAP: usize = 2 * 1024 * 1024;
const GQL_BODY_CAP: usize = 32 * 1024;
const PAGE_SIZE: usize = 30;

static mut JSON_BUF: [u8; JSON_BUF_CAP] = [0; JSON_BUF_CAP];
static mut GQL_BODY_BUF: [u8; GQL_BODY_CAP] = [0; GQL_BODY_CAP];
// Kept separately from the outgoing GraphQL body; do not consume WAMR stack.
static mut SEARCH_QUERY: [u8; GQL_BODY_CAP] = [0; GQL_BODY_CAP];

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.komiic.koma",
    name: "Komiic",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "繁體中文日本漫畫書庫（如《堀桑與宮村君》），將同一作品的連載分話與單行本分別編目；支援雙網域鏡像、登入與原站評論，瀏覽受每日圖片額度限制。",
    content_rating: "nsfw",
};

const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    home: false,
    filters: false,
    settings: true,
    image_request: true,
    credentials: true,
};

const QUERY_POPULAR: &[u8] = b"query hotComics($pagination: Pagination!) { comics: hotComics(pagination: $pagination) { id title description status imageUrl authors { id name } categories { id name } } }";
const QUERY_SEARCH: &[u8] = b"query searchComicQuery($keyword: String!, $pagination: Pagination!) { comics: searchComics(keyword: $keyword, pagination: $pagination) { id title description status imageUrl authors { id name } categories { id name } } }";
const QUERY_DETAIL: &[u8] = b"query chapterByComicId($comicId: ID!) { comicById(comicId: $comicId) { id title description status imageUrl authors { id name } categories { id name } warnings } chaptersByComicId(comicId: $comicId) { id serial type size dateCreated } }";
const QUERY_IMAGE_TICKET: &[u8] = b"query getImageTicket($kid: String!) { getImageTicket(kid: $kid) { url ticket kid } }";
const QUERY_PAGES: &[u8] = b"query imagesByChapterId($chapterId: ID!) { imagesByChapterId(chapterId: $chapterId) { kid } }";


fn json_slice(len: usize) -> &'static [u8] {
    unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(JSON_BUF) as *const u8, len) }
}

fn json_buf() -> &'static mut [u8] {
    unsafe { &mut *core::ptr::addr_of_mut!(JSON_BUF) }
}

fn gql_body_buf() -> &'static mut [u8] {
    unsafe { &mut *core::ptr::addr_of_mut!(GQL_BODY_BUF) }
}

fn strip_prefix<'a>(value: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    if value.len() <= prefix.len() || &value[..prefix.len()] != prefix {
        None
    } else {
        Some(&value[prefix.len()..])
    }
}

fn decode_body_text(resp: &[u8]) -> Option<usize> {
    let marker = b"\"bodyText\":\"";
    let mut i = find_subslice(resp, marker)? + marker.len();
    let out = json_buf();
    let mut c = 0usize;
    while i < resp.len() {
        let b = resp[i];
        if b == b'\\' && i + 1 < resp.len() {
            let next = resp[i + 1];
            let unescaped = match next {
                b'"' => b'"',
                b'\\' => b'\\',
                b'/' => b'/',
                b'n' => b'\n',
                b'r' => b'\r',
                b't' => b'\t',
                b'b' => 0x08,
                b'f' => 0x0c,
                _ => next,
            };
            if c >= out.len() {
                return None;
            }
            out[c] = unescaped;
            c += 1;
            i += 2;
            continue;
        }
        if b == b'"' {
            return Some(c);
        }
        if c >= out.len() {
            return None;
        }
        out[c] = b;
        c += 1;
        i += 1;
    }
    None
}

#[derive(Copy, Clone)]
enum FetchError {
    Network,
    NotFound,
    RateLimit,
    ImageQuotaExhausted,
    ClientError,
    ServerError,
    Graphql,
    AuthRequired,
    StaleSession,
    Cancelled,
}

fn fetch_error_code(e: FetchError) -> (&'static str, &'static str) {
    match e {
        FetchError::Network => ("network_error", "connection or timeout failure"),
        FetchError::NotFound => ("not_found", "resource not found"),
        FetchError::RateLimit => ("rate_limited", "rate limited by server"),
        FetchError::ImageQuotaExhausted => ("image_quota_exhausted", "daily image quota exhausted"),
        FetchError::ClientError => ("client_error", "client error (4xx)"),
        FetchError::ServerError => ("server_error", "server error (5xx)"),
        FetchError::Graphql => ("graphql_error", "graphql error response"),
        FetchError::AuthRequired => ("auth_required", "Komiic account session unavailable"),
        FetchError::StaleSession => ("network_error", "account session changed"),
        FetchError::Cancelled => ("cancelled", "source request cancelled"),
    }
}

fn image_quota_error(error: &serde_json::Value) -> bool {
    error["path"][0].as_str() == Some("getImageTicket")
        && error["extensions"]["code"].as_str() == Some("QUOTA_EXCEEDED")
}

fn post_graphql(req: &[u8], body: &[u8]) -> Result<&'static [u8], FetchError> {
    post_graphql_with_session(req, body, false)
}

fn post_graphql_with_session(req: &[u8], body: &[u8], image_ticket: bool) -> Result<&'static [u8], FetchError> {
    if let Some(result) = session::graphql(req, body, image_ticket) {
        return result;
    }
    let mut api_url = [0u8; 64];
    let mut n = 0;
    if !write_bytes(&mut api_url, &mut n, selected_base(req)) || !write_bytes(&mut api_url, &mut n, b"/api/query") { return Err(FetchError::Network); }
    let req_len = build_post_request(http_req_buf(), &api_url[..n], body, b"application/json", None)
        .ok_or(FetchError::Network)?;
    let mut resp_len = 0usize;
    let mut failed = true;
    let mut attempt = 0u8;
    while attempt < 3 {
        let req = &http_req_buf()[..req_len];
        match http_request(req, http_out()) {
            Ok(n) => {
                resp_len = n;
                failed = false;
                break;
            }
            Err(_) => {
                if attempt < 2 {
                    log_info(b"komiic: http transport error, retrying");
                }
            }
        }
        attempt += 1;
    }
    if failed {
        return Err(FetchError::Network);
    }

    let resp = &http_out()[..resp_len];
    if !contains_bytes(resp, br#""ok":true"#) {
        let err = if let Some(code_bytes) = extract_json_number(resp, b"status") {
            match parse_status_code(code_bytes) {
                404 => FetchError::NotFound,
                429 => FetchError::RateLimit,
                400..=499 => FetchError::ClientError,
                500..=599 => FetchError::ServerError,
                _ => FetchError::Network,
            }
        } else {
            FetchError::Network
        };
        return Err(err);
    }

    let len = decode_body_text(resp).ok_or(FetchError::Network)?;
    let body = json_slice(len);
    if image_ticket {
        if let Some(errors) = json_object_member(body, b"errors") {
            if let Ok(items) = serde_json::from_slice::<alloc::vec::Vec<serde_json::Value>>(errors) {
                if items.iter().any(image_quota_error) {
                    return Err(FetchError::ImageQuotaExhausted);
                }
            }
        }
    }
    if contains_bytes(body, br#""errors":["#) || contains_bytes(body, br#""errors":[{"#) {
        return Err(FetchError::Graphql);
    }
    Ok(body)
}

fn build_search_body(query: &[u8], page: usize) -> Option<usize> {
    let dst = gql_body_buf();
    let mut c = 0usize;
    write_bytes(dst, &mut c, br#"{"query":""#).then_some(())?;
    append_json_escaped(dst, &mut c, QUERY_SEARCH).then_some(())?;
    write_bytes(dst, &mut c, br#"","variables":{"keyword":""#).then_some(())?;
    append_json_escaped(dst, &mut c, query).then_some(())?;
    write_bytes(dst, &mut c, br#"","pagination":{"offset":"#).then_some(())?;
    write_usize(dst, &mut c, page.saturating_sub(1).saturating_mul(20)).then_some(())?;
    // Request one extra result so a full final page does not advertise more.
    write_bytes(dst, &mut c, br#","limit":21,"orderBy":"MONTH_VIEWS","asc":false}}}"#).then_some(())?;
    Some(c)
}

fn build_detail_body(id: &[u8]) -> Option<usize> {
    let dst = gql_body_buf();
    let mut c = 0usize;
    write_bytes(dst, &mut c, br#"{"query":""#).then_some(())?;
    append_json_escaped(dst, &mut c, QUERY_DETAIL).then_some(())?;
    write_bytes(dst, &mut c, br#"","variables":{"comicId":""#).then_some(())?;
    append_json_escaped(dst, &mut c, id).then_some(())?;
    write_bytes(dst, &mut c, br#""}}"#).then_some(())?;
    Some(c)
}

fn build_pages_body(id: &[u8]) -> Option<usize> {
    let dst = gql_body_buf();
    let mut c = 0usize;
    write_bytes(dst, &mut c, br#"{"query":""#).then_some(())?;
    append_json_escaped(dst, &mut c, QUERY_PAGES).then_some(())?;
    write_bytes(dst, &mut c, br#"","variables":{"chapterId":""#).then_some(())?;
    append_json_escaped(dst, &mut c, id).then_some(())?;
    write_bytes(dst, &mut c, br#""}}"#).then_some(())?;
    Some(c)
}

fn build_image_ticket_body(kid: &[u8]) -> Option<usize> {
    let dst = gql_body_buf();
    let mut c = 0usize;
    write_bytes(dst, &mut c, br#"{"query":""#).then_some(())?;
    append_json_escaped(dst, &mut c, QUERY_IMAGE_TICKET).then_some(())?;
    write_bytes(dst, &mut c, br#"","variables":{"kid":""#).then_some(())?;
    append_json_escaped(dst, &mut c, kid).then_some(())?;
    write_bytes(dst, &mut c, br#""}}"#).then_some(())?;
    Some(c)
}

fn find_object_after_key<'a>(data: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut pattern = [0u8; 64];
    let needed = key.len() + 4;
    if needed > pattern.len() {
        return None;
    }
    pattern[0] = b'"';
    pattern[1..1 + key.len()].copy_from_slice(key);
    pattern[1 + key.len()] = b'"';
    pattern[2 + key.len()] = b':';
    pattern[3 + key.len()] = b'{';
    let start = find_subslice(data, &pattern[..needed])? + needed - 1;
    let mut i = start;
    let mut depth = 0i32;
    let mut in_string = false;
    while i < data.len() {
        let b = data[i];
        if in_string {
            if b == b'\\' {
                i += 1;
            } else if b == b'"' {
                in_string = false;
            }
        } else {
            match b {
                b'"' => in_string = true,
                b'{' | b'[' => depth += 1,
                b'}' | b']' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(&data[start..i + 1]);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn write_names_from_array(payload: &mut [u8], c: &mut usize, obj: &[u8], key: &[u8]) -> bool {
    if let Some(mut iter) = JsonArrayIter::new(obj, key) {
        let mut count = 0usize;
        while let Some(item) = iter.next_object() {
            let Some(name) = extract_json_string(item, b"name") else {
                continue;
            };
            if count > 0 && !write_bytes(payload, c, b",") {
                return false;
            }
            if !(write_bytes(payload, c, b"\"")
                && append_json_unescaped_then_escaped(payload, c, name)
                && write_bytes(payload, c, b"\""))
            {
                return false;
            }
            count += 1;
        }
    }
    true
}

// Only the provider's observed public cover shape can skip the ticket resolver.
// Unknown URLs, image-ticket endpoints and malformed identities keep the old path.
const PUBLIC_COVER_BASE: &[u8] = b"https://public.komiic.com/";
const MIRROR_PUBLIC_COVER_BASE: &[u8] = b"https://public.komiic.cc/";
const PUBLIC_COVER_PATHS: [&[u8]; 2] =
    [b"https://public.komiic.com/comics/", b"https://public.komiic.cc/comics/"];
fn public_cover(url: &[u8]) -> bool {
    let Some(rest) = PUBLIC_COVER_PATHS.iter().find_map(|prefix| url.strip_prefix(*prefix)) else { return false };
    let Some(split) = rest.iter().position(|b| *b == b'/') else { return false };
    let (owner, tail) = rest.split_at(split);
    owner.len() == 32 && owner.iter().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        && matches!(tail, b"/cover.jpg" | b"/cover.webp")
}
// Both API origins keep returning public.komiic.com cover URLs. The .cc mirror
// serves the same paths on its own host, so direct connections must not leak
// public covers back to the .com origin.
fn append_cover(payload: &mut [u8], c: &mut usize, cover: &[u8], is_mirror: bool) -> bool {
    if is_mirror {
        if let Some(rest) = cover.strip_prefix(PUBLIC_COVER_BASE) {
            return write_bytes(payload, c, MIRROR_PUBLIC_COVER_BASE) &&
                append_json_unescaped_then_escaped(payload, c, rest);
        }
    }
    append_json_unescaped_then_escaped(payload, c, cover)
}
fn valid_warning_array(obj: &[u8]) -> bool {
    let Some(raw)=json_object_member(obj,b"warnings") else {return false};
    if !strict_json::valid(raw) || raw.first()!=Some(&b'[') || raw.last()!=Some(&b']') {return false}
    let mut i=1usize;
    while i+1<raw.len() {
        while i+1<raw.len() && raw[i].is_ascii_whitespace() {i+=1}
        if raw[i]==b']' {break}
        if raw[i]!=b'"' {return false}
        i+=1;
        while i<raw.len() && raw[i]!=b'"' {if raw[i]==b'\\' {i+=1}i+=1}
        if i>=raw.len() {return false}i+=1;
        while i+1<raw.len() && raw[i].is_ascii_whitespace() {i+=1}
        if raw[i]==b',' {i+=1} else if raw[i]!=b']' {return false}
    }
    true
}
// Reference metadata presents provider categories followed by its warning
// strings. A missing or malformed requested warnings array is not an empty one.
fn write_detail_tags(payload: &mut [u8], c: &mut usize, obj: &[u8]) -> bool {
    let begin = *c;
    if !write_names_from_array(payload, c, obj, b"categories") { return false; }
    let Some(raw) = json_object_member(obj, b"warnings") else { return false };
    if !strict_json::valid(raw) || raw.first()!=Some(&b'[') || raw.last()!=Some(&b']') { return false; }
    let mut i=1usize;
    while i+1<raw.len() {
        while i+1<raw.len() && raw[i].is_ascii_whitespace() {i+=1}
        if raw[i]==b']' {break}
        if raw[i]!=b'"' {return false}
        i+=1; let start=i;
        while i<raw.len() && raw[i]!=b'"' {
            if raw[i]==b'\\' {i+=1}
            i+=1;
        }
        if i>=raw.len() {return false}
        let value=&raw[start..i];
        if *c>begin && !write_bytes(payload,c,b",") {return false}
        if !(write_bytes(payload,c,b"\"") && append_json_unescaped_then_escaped(payload,c,value) && write_bytes(payload,c,b"\"")) {return false}
        i+=1;while i+1<raw.len() && raw[i].is_ascii_whitespace(){i+=1}
        if raw[i]==b',' {i+=1} else if raw[i]!=b']' {return false}
    }
    true
}
fn write_manga_card(payload: &mut [u8], c: &mut usize, obj: &[u8], req: &[u8]) -> bool {
    // GraphQL fields can be reordered (including AI metadata serialization).
    // A nested authors[].id must never become the work ID.
    let id = match koma_source_sdk::source_protocol::raw_string(obj, b"id").ok().flatten() {
        Some(v) => v,
        None => return true,
    };
    let title = extract_json_string(obj, b"title").unwrap_or(b"Unknown");
    let cover = extract_json_string(obj, b"imageUrl").unwrap_or(b"");
    let status = normalize_status(extract_json_string(obj, b"status").unwrap_or(b""));
    let is_mirror = selected_base(req) == MIRROR;

    write_bytes(payload, c, br#"{"id":"kic:"#)
        && append_json_escaped(payload, c, id)
        && write_bytes(payload, c, br#"","title":""#)
        && append_json_unescaped_then_escaped(payload, c, title)
        && write_bytes(payload, c, br#"","cover":{"kind":"url","url":""#)
        && append_cover(payload, c, cover, is_mirror)
        && write_bytes(payload, c, b"\"")
        && if public_cover(cover) {
            write_bytes(payload, c, br#", "headers":{"accept":"image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8","referer":""#)
                && write_bytes(payload, c, selected_base(req))
                && write_bytes(payload, c, br#"/"}"#)
        } else { true }
        && write_bytes(payload, c, br#"},"authors":["#)
        && write_names_from_array(payload, c, obj, b"authors")
        && write_bytes(payload, c, br#"],"status":""#)
        && write_bytes(payload, c, status)
        && write_bytes(payload, c, br#"","contentRating":"nsfw","sourceTags":["komiic"]"#)
        // Prefer actual provider categories over the legacy source identity tag.
        // Keep the host's existing author/status/tags fallback order: no listInfo
        // override and no extra query. Absent/unrequested categories stay absent.
        && if koma_source_sdk::source_protocol::feature(req, koma_source_sdk::list_info::HOST_FEATURE) {
            let categories = koma_source_sdk::source_protocol::direct(obj, b"categories").ok().flatten();
            match categories.map(<[u8]>::trim_ascii) {
                Some(raw) if raw.first() == Some(&b'[') && raw.last() == Some(&b']') && strict_json::valid(raw) => {
                    write_bytes(payload, c, br#", "tags":["#)
                        && write_names_from_array(payload, c, obj, b"categories")
                        && write_bytes(payload, c, b"]")
                }
                _ => true,
            }
        } else { true }
        && write_bytes(payload, c, b"}")
}

fn normalize_status(status: &[u8]) -> &'static [u8] {
    if status == b"ONGOING" {
        b"ongoing"
    } else if status == b"END" {
        b"completed"
    } else {
        b"unknown"
    }
}

fn write_manga_list(operation: &str, api_json: &[u8], page: usize, req: &[u8]) -> u32 {
    write_manga_list_page(operation, api_json, PAGE_SIZE, Some(page), false, req)
}

fn write_manga_list_page(operation: &str, api_json: &[u8], page_size: usize, search_page: Option<usize>, lookahead: bool, req: &[u8]) -> u32 {
    let payload = payload_buf();
    let mut c = 0usize;
    if !write_bytes(payload, &mut c, br#"{"items":["#) {
        return write_error(operation, "internal_error", "overflow");
    }
    let mut iter = match JsonArrayIter::new(api_json, b"comics") {
        Some(v) => v,
        None => return write_error(operation, "parse_error", "missing comics"),
    };
    let mut written = 0usize;
    let mut extra_result = false;
    while let Some(obj) = iter.next_object() {
        if written >= page_size {
            extra_result = true;
            break;
        }
        if written > 0 && !write_bytes(payload, &mut c, b",") {
            return write_error(operation, "internal_error", "overflow");
        }
        if !write_manga_card(payload, &mut c, obj, req) {
            return write_error(operation, "internal_error", "overflow");
        }
        written += 1;
    }
    let has_more = if lookahead { extra_result } else { written == page_size };
    if !(write_bytes(payload, &mut c, br#"],"page":{"nextCursor":"#)
        && if has_more && search_page.is_some() {
            write_bytes(payload, &mut c, b"\"")
                && write_usize(payload, &mut c, search_page.unwrap_or(1).saturating_add(1))
                && write_bytes(payload, &mut c, b"\"")
        } else { write_bytes(payload, &mut c, b"null") }
        && write_bytes(payload, &mut c, br#","hasMore":"#)
        && write_bytes(payload, &mut c, if has_more { b"true" } else { b"false" })
        && write_bytes(payload, &mut c, br#"}}"#))
    {
        return write_error(operation, "internal_error", "overflow");
    }
    write_success_payload(operation, c)
}

fn run_search(req: &[u8]) -> u32 {
    // The request carries a JSON string: decode once before GraphQL JSON
    // encoding, otherwise quotes and backslashes are escaped twice.
    let args = json_object_member(req, b"args").unwrap_or(req);
    let raw = match json_object_member(args, b"query") {
        None => return run_popular_list("search", req),
        Some(v) if v.len() >= 2 && v[0] == b'"' && v[v.len() - 1] == b'"' => &v[1..v.len()-1],
        Some(_) => return write_error("search", "invalid_request", "invalid query"),
    };
    let decoded = unsafe { &mut *core::ptr::addr_of_mut!(SEARCH_QUERY) };
    let query = match koma_source_sdk::plain_text::decode_json_content(raw, decoded) {
        Ok(v) => v,
        Err(_) => return write_error("search", "invalid_request", "invalid query"),
    };
    if core::str::from_utf8(query).map(|v| v.trim().is_empty()).unwrap_or(false) {
        return run_popular_list("search", req);
    }
    let page = koma_source_sdk::json_utils::request_page_number(req);
    let body_len = match build_search_body(query, page) {
        Some(v) => v,
        None => return write_error("search", "internal_error", "body overflow"),
    };
    let body = &gql_body_buf()[..body_len];
    let api_json = match post_graphql(req, body) {
        Ok(v) => v,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error("search", c, m);
        }
    };
    write_manga_list_page("search", api_json, 20, Some(page), true, req)
}

fn run_popular_list(operation: &str, req: &[u8]) -> u32 {
    let page = koma_source_sdk::json_utils::request_page_number(req);
    let body_len = match browse::build_list(req, page) {
        Ok(v) => v,
        Err(()) => return write_error(operation, "invalid_request", "invalid listing or filters"),
    };
    let body = &gql_body_buf()[..body_len];
    let api_json = match post_graphql(req, body) {
        Ok(v) => v,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error(operation, c, m);
        }
    };
    write_manga_list(operation, api_json, page, req)
}

fn run_get_manga_list(req: &[u8]) -> u32 {
    let args = json_object_member(req, b"args").unwrap_or(req);
    if let Some(output) = extract_json_string(args, b"listingId").and_then(|id| recommendations::run(req, id)) {
        return output;
    }
    run_popular_list("get_manga_list", req)
}

fn run_get_listings(req: &[u8]) -> u32 {
    let payload = payload_buf();
    let mut c = 0usize;
    if !write_bytes(payload, &mut c, r#"{"listings":[{"id":"popular","name":"熱門","kind":"popular","supportsPaging":true,"supportsFilters":false},{"id":"latest","name":"最近更新","kind":"latest","supportsPaging":true,"supportsFilters":false},{"id":"reader-recommended-week","name":"讀者推薦 · 本週","supportsFilters":false},{"id":"reader-recommended-month","name":"讀者推薦 · 本月","supportsFilters":false},{"id":"reader-recommended-year","name":"讀者推薦 · 年度","supportsFilters":false},{"id":"ai-recommended","name":"AI 推薦","supportsFilters":false}]}"#.as_bytes()) {
        return write_error("get_listings", "internal_error", "overflow");
    }
    write_ui_payload("get_listings", req, c)
}

// A missing/invalid optional translation must not discard an otherwise valid schema.
fn write_ui_payload(operation: &str, request: &[u8], original_len: usize) -> u32 {
    let len = match localization::render(operation, request, &payload_buf()[..original_len], body_buf()) {
        Ok(len) => { payload_buf()[..len].copy_from_slice(&body_buf()[..len]); len },
        Err(_) => original_len,
    };
    write_success_payload(operation, len)
}

// The popular listing is not an independent home feed.
fn run_get_home(_req: &[u8]) -> u32 {
    write_error("get_home", "not_implemented", "not supported")
}

fn run_get_manga(req: &[u8]) -> u32 {
    let manga_id = match extract_json_string(req, b"mangaId") {
        Some(v) => v,
        None => return write_error("get_manga", "invalid_request", "missing mangaId"),
    };
    let id = match strip_prefix(manga_id, b"kic:") {
        Some(v) => v,
        None => return write_error("get_manga", "invalid_request", "bad mangaId"),
    };
    let body_len = match build_detail_body(id) {
        Some(v) => v,
        None => return write_error("get_manga", "internal_error", "body overflow"),
    };
    let body = &gql_body_buf()[..body_len];
    let api_json = match post_graphql(req, body) {
        Ok(v) => v,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error("get_manga", c, m);
        }
    };
    let obj = match find_object_after_key(api_json, b"comicById") {
        Some(v) => v,
        None => return write_error("get_manga", "parse_error", "missing comicById"),
    };
    if !valid_warning_array(obj) {
        return write_error("get_manga", "parse_error", "invalid warning metadata");
    }
    let title = extract_json_string(obj, b"title").unwrap_or(b"Unknown");
    let desc = extract_json_string(obj, b"description").unwrap_or(b"");
    let cover = extract_json_string(obj, b"imageUrl").unwrap_or(b"");
    let status = normalize_status(extract_json_string(obj, b"status").unwrap_or(b""));
    let is_mirror = selected_base(req) == MIRROR;
    let payload = payload_buf();
    let mut c = 0usize;
    let ok = write_bytes(payload, &mut c, br#"{"manga":{"id":"kic:"#)
        && append_json_escaped(payload, &mut c, id)
        && write_bytes(payload, &mut c, br#"","title":""#)
        && append_json_unescaped_then_escaped(payload, &mut c, title)
        && write_bytes(payload, &mut c, br#"","alternateTitles":[],"description":""#)
        && append_json_unescaped_then_escaped(payload, &mut c, desc)
        && write_bytes(payload, &mut c, br#"","cover":{"kind":"url","url":""#)
        && append_cover(payload, &mut c, cover, is_mirror)
        && write_bytes(payload, &mut c, br#""},"authors":["#)
        && write_names_from_array(payload, &mut c, obj, b"authors")
        && write_bytes(payload, &mut c, br#"],"artists":[],"status":""#)
        && write_bytes(payload, &mut c, status)
        && write_bytes(payload, &mut c, br#"","contentRating":"nsfw","language":"zh","tags":["#)
        && write_detail_tags(payload, &mut c, obj)
        && write_bytes(payload, &mut c, br#"],"links":[{"kind":"source","url":""#)
        && write_bytes(payload, &mut c, selected_base(req))
        && write_bytes(payload, &mut c, b"/comic/")
        && append_json_escaped(payload, &mut c, id)
        && write_bytes(payload, &mut c, br#""}]}}"#);
    if !ok {
        return write_error("get_manga", "internal_error", "overflow");
    }
    write_success_payload("get_manga", c)
}

fn direct_json_string<'a>(obj:&'a [u8],key:&[u8])->Option<&'a [u8]> {
    json_object_member(obj,key)?.strip_prefix(b"\"")?.strip_suffix(b"\"")
}
fn run_get_chapters(req: &[u8]) -> koma_source_sdk::chapters::ChapterResult<'static, u32> {
    let manga_id = match extract_json_string(req, b"mangaId") {
        Some(v) => v,
        None => return Err(write_error("get_chapters", "invalid_request", "missing mangaId")),
    };
    let id = match strip_prefix(manga_id, b"kic:") {
        Some(v) => v,
        None => return Err(write_error("get_chapters", "invalid_request", "bad mangaId")),
    };
    let body_len = match build_detail_body(id) {
        Some(v) => v,
        None => return Err(write_error("get_chapters", "internal_error", "body overflow")),
    };
    let body = &gql_body_buf()[..body_len];
    let api_json = match post_graphql(req, body) {
        Ok(v) => v,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return Err(write_error("get_chapters", c, m));
        }
    };
    let chapter_filter = json_object_member(req, b"settings")
        .and_then(|settings| extract_json_string(settings, b"CHAPTER_FILTER"))
        .unwrap_or(b"all");
    let context=json_object_member(req,b"hostFeatures").map(|v|v.starts_with(b"[")&&v.ends_with(b"]")&&v[1..v.len()-1].split(|c|*c==b',').any(|s|s.trim_ascii()==br#""source_chapter_exclusions_v1""#)).unwrap_or(false);
    let filtered=chapter_filter==b"chapter" || chapter_filter==b"book";
    let exact=if context && filtered {json_object_member(req,b"args").and_then(|a|json_object_member(a,b"chapterId"))}else{None};
    let target=match exact {None=>None,Some(v)=>match v.strip_prefix(b"\"kic-ch:").and_then(|v|v.strip_suffix(b"\"")){Some(v) if !v.is_empty()=>Some(v),_=>return Err(write_error("get_chapters","invalid_request","invalid chapterId"))}};
    // Only the new Host exclusion path changes: validate the entire response,
    // work ownership and entry types before hiding retained rows. Repeated business
    // IDs of the same edition are merged; conflicting edition IDs still fail.
    let strict_array=if context && filtered {
        if !strict_json::valid(api_json){return Err(write_error("get_chapters","parse_error","invalid complete response"))}
        let data=match json_object_member(api_json,b"data"){Some(v)=>v,None=>return Err(write_error("get_chapters","parse_error","missing data"))};
        let comic=match json_object_member(data,b"comicById"){Some(v)=>v,None=>return Err(write_error("get_chapters","parse_error","missing comic"))};
        let owner=json_object_member(comic,b"id").and_then(|v|v.strip_prefix(b"\"")).and_then(|v|v.strip_suffix(b"\""));
        if owner!=Some(id){return Err(write_error("get_chapters","parse_error","comic identity mismatch"))}
        let arr=match json_object_member(data,b"chaptersByComicId"){Some(v)=>v,None=>return Err(write_error("get_chapters","parse_error","missing chapter array"))};
        let count=match strict_json::object_count(arr){Some(v) if v<=8192=>v,_=>return Err(write_error("get_chapters","parse_error","invalid chapter array"))};
        let mut seen:[&[u8];8192]=[&[];8192];let mut editions=[false;8192];let mut used=0;
        let mut it=match JsonArrayIter::from_raw_array(arr){Some(v)=>v,None=>return Err(write_error("get_chapters","parse_error","invalid chapter array"))};
        while let Some(row)=it.next_object(){
            let cid=match json_object_member(row,b"id").and_then(|v|v.strip_prefix(b"\"")).and_then(|v|v.strip_suffix(b"\"")){Some(v) if !v.is_empty() && v.iter().all(|c|c.is_ascii_alphanumeric() || matches!(*c,b'-'|b'_'))=>v,_=>return Err(write_error("get_chapters","parse_error","invalid chapter identity"))};
            let typ=json_object_member(row,b"type").and_then(|v|v.strip_prefix(b"\"")).and_then(|v|v.strip_suffix(b"\""));
            if !matches!(typ, Some(b"chapter") | Some(b"book")) || used>=count{return Err(write_error("get_chapters","parse_error","invalid chapter metadata"))}
            if let Some(previous)=seen[..used].iter().position(|id| *id==cid) {
                if editions[previous] != (typ==Some(b"book")) {return Err(write_error("get_chapters","parse_error","conflicting chapter edition"))}
            }
            seen[used]=cid;editions[used]=typ==Some(b"book");used+=1;
        }
        if used!=count || target.is_some_and(|id|!seen[..used].contains(&id)){return Err(write_error("get_chapters","not_found","chapter does not belong to manga"))}
        Some(arr)
    } else {None};
    use koma_source_sdk::chapters::{Chapter, ChapterNumber, ChapterPage, ChapterPlacement, GroupedChapters};
    let sdk_error = |e: koma_source_sdk::source::SourceError| write_error("get_chapters", e.code(), e.message());
    let mut catalog = GroupedChapters::new(payload_buf(), req).map_err(sdk_error)?;
    let mut iter = if let Some(v) = strict_array { JsonArrayIter::from_raw_array(v) }
        else { JsonArrayIter::new(api_json, b"chaptersByComicId") }
        .ok_or_else(|| write_error("get_chapters", "parse_error", "missing chaptersByComicId"))?;
    let mut seen = alloc::collections::BTreeMap::new();
    let mut position = 0u64;
    while let Some(obj) = iter.next_object() {
        let ordinal = position;
        position += 1;
        let ch_id = match if strict_array.is_some() { direct_json_string(obj, b"id") } else { extract_json_string(obj, b"id") } {
            Some(v) => v, None => continue,
        };
        let serial = if strict_array.is_some() { direct_json_string(obj, b"serial") } else { extract_json_string(obj, b"serial") }.unwrap_or(b"");
        let typ = if strict_array.is_some() { direct_json_string(obj, b"type") } else { extract_json_string(obj, b"type") }.unwrap_or(b"");
        if let Some(previous_type) = seen.get(ch_id) {
            if *previous_type != typ {
                return Err(write_error("get_chapters", "parse_error", "conflicting chapter edition"));
            }
            continue;
        }
        seen.insert(ch_id, typ);
        if let Some(target) = target { if ch_id != target { continue; } }
        else if filtered && typ != chapter_filter { continue; }
        let size = if strict_array.is_some() { json_object_member(obj, b"size").filter(|v| !v.is_empty() && v.iter().all(u8::is_ascii_digit)) }
            else { extract_json_number(obj, b"size") }.unwrap_or(b"0");
        let date = if strict_array.is_some() { direct_json_string(obj, b"dateCreated") } else { extract_json_string(obj, b"dateCreated") }.unwrap_or(b"");
        let mut serial_buf = alloc::vec![0; serial.len()];
        let serial_text = koma_source_sdk::plain_text::decode_json_content(serial, &mut serial_buf)
            .map_err(|e| write_error("get_chapters", "parse_error", e))?;
        let mut date_buf = alloc::vec![0; date.len()];
        let date_text = koma_source_sdk::plain_text::decode_json_content(date, &mut date_buf)
            .map_err(|e| write_error("get_chapters", "parse_error", e))?;
        let mut title = alloc::vec::Vec::new();
        title.extend_from_slice(serial_text);
        title.extend_from_slice(if typ == b"book" { "卷".as_bytes() } else { "話".as_bytes() });
        title.extend_from_slice("（".as_bytes()); title.extend_from_slice(size); title.extend_from_slice("P）".as_bytes());
        let mut id_buf = alloc::vec::Vec::from(b"kic-ch:".as_slice()); id_buf.extend_from_slice(ch_id);
        let mut manga = alloc::vec::Vec::from(b"kic:".as_slice()); manga.extend_from_slice(id);
        let mut chapter = Chapter::new(&id_buf, &manga, &title);
        chapter.chapter_number = Some(ChapterNumber::Text(serial_text));
        chapter.volume_number = (typ == b"book" && valid_chapter_serial(serial)).then_some(ChapterNumber::Text(serial_text));
        chapter.language = Some(b"zh");
        chapter.scanlator = Some(if typ == b"book" { "單行本".as_bytes() } else { "連載".as_bytes() });
        chapter.published_at = Some(date_text);
        chapter.page_count = Some(core::str::from_utf8(size).ok().and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| write_error("get_chapters", "parse_error", "invalid chapter size"))?);
        // The official store retains chaptersByComicId verbatim; its chapter
        // view filters by type without reordering. Preserve that complete raw
        // position, including unnamed serials. Volumes and serial chapters stay
        // separate; an unknown type gets a singleton group, never a guessed run.
        let mut manual_group = alloc::vec::Vec::from(b"manual:".as_slice()); manual_group.extend_from_slice(ch_id);
        let group = if typ == b"chapter" || typ == b"book" { typ } else { &manual_group };
        catalog.push(chapter, ChapterPlacement::InGroup { group, position: ordinal }).map_err(sdk_error)?;
    }
    if let Some(arr) = strict_array.filter(|_| target.is_none()) {
        let mut excluded = catalog.with_excluded_ids(ChapterPage::Complete).map_err(sdk_error)?;
        let mut it = JsonArrayIter::from_raw_array(arr).unwrap();
        while let Some(row) = it.next_object() {
            if direct_json_string(row, b"type").unwrap_or(b"") == chapter_filter { continue; }
            let mut id = alloc::vec::Vec::from(b"kic-ch:".as_slice());
            id.extend_from_slice(direct_json_string(row, b"id").unwrap_or(b""));
            excluded.push(&id).map_err(sdk_error)?;
        }
        excluded.finish().map_err(sdk_error)
    } else {
        catalog.finish(ChapterPage::Complete).map_err(sdk_error)
    }
}
fn write_chapter_error(pointer: u32) -> u32 { pointer }

fn valid_chapter_serial(serial: &[u8]) -> bool {
    if serial.is_empty() { return false; }
    let mut decimal = false;
    for (index, byte) in serial.iter().enumerate() {
        if *byte == b'.' && !decimal && index > 0 && index + 1 < serial.len() {
            decimal = true;
        } else if !byte.is_ascii_digit() { return false; }
    }
    true
}

fn run_get_pages(req: &[u8]) -> u32 {
    let chapter_id = match extract_json_string(req, b"chapterId") {
        Some(v) => v,
        None => return write_error("get_pages", "invalid_request", "missing chapterId"),
    };
    let id = match strip_prefix(chapter_id, b"kic-ch:") {
        Some(v) => v,
        None => return write_error("get_pages", "invalid_request", "bad chapterId"),
    };
    let body_len = match build_pages_body(id) {
        Some(v) => v,
        None => return write_error("get_pages", "internal_error", "body overflow"),
    };
    let body = &gql_body_buf()[..body_len];
    let api_json = match post_graphql(req, body) {
        Ok(v) => v,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error("get_pages", c, m);
        }
    };
    let payload = payload_buf();
    let mut c = 0usize;
    if !(write_bytes(payload, &mut c, br#"{"chapterId":"kic-ch:"#)
        && append_json_escaped(payload, &mut c, id)
        && write_bytes(payload, &mut c, br#"","pages":["#))
    {
        return write_error("get_pages", "internal_error", "overflow");
    }
    let mut iter = match JsonArrayIter::new(api_json, b"imagesByChapterId") {
        Some(v) => v,
        None => return write_error("get_pages", "parse_error", "missing imagesByChapterId"),
    };
    let mut index = 0usize;
    while let Some(obj) = iter.next_object() {
        let kid = match extract_json_string(obj, b"kid") {
            Some(v) => v,
            None => continue,
        };
        if index > 0 && !write_bytes(payload, &mut c, b",") {
            return write_error("get_pages", "internal_error", "overflow");
        }
        let ok = write_bytes(payload, &mut c, br#"{"id":"page:"#)
            && write_usize(payload, &mut c, index)
            && write_bytes(payload, &mut c, br#"","index":"#)
            && write_usize(payload, &mut c, index)
            && write_bytes(payload, &mut c, br#","image":{"kind":"url","url":""#)
            && write_bytes(payload, &mut c, if selected_base(req) == MIRROR { MIRROR_IMAGE_BASE } else { IMAGE_BASE })
            && append_json_escaped(payload, &mut c, kid)
            && write_bytes(payload, &mut c, br#""}}"#);
        if !ok {
            return write_error("get_pages", "internal_error", "overflow");
        }
        index += 1;
    }
    if !write_bytes(payload, &mut c, b"]}") {
        return write_error("get_pages", "internal_error", "overflow");
    }
    write_success_payload("get_pages", c)
}

fn run_get_image_request(req: &[u8]) -> u32 {
    let url = match extract_json_string(req, b"url") {
        Some(v) if !v.is_empty() => v,
        _ => return write_error("get_image_request", "invalid_request", "missing url"),
    };
    // Keep the existing page:index identity. The original image URL carries kid;
    // pageId is also used by persisted reader and download cache entries.
    let kid = strip_prefix(url, IMAGE_BASE).or_else(|| strip_prefix(url, MIRROR_IMAGE_BASE));
    let ticket_response = if let Some(kid) = kid {
        let body_len = match build_image_ticket_body(kid) {
            Some(v) => v,
            None => return write_error("get_image_request", "internal_error", "body overflow"),
        };
        let api_json = match post_graphql_with_session(req, &gql_body_buf()[..body_len], true) {
            Ok(v) => v,
            Err(e) => {
                let (code, message) = if matches!(e, FetchError::ImageQuotaExhausted)
                    && !koma_source_sdk::source_protocol::feature(req, b"source_image_response_errors_v1")
                {
                    ("rate_limited", "daily image quota exhausted")
                } else {
                    fetch_error_code(e)
                };
                return write_error("get_image_request", code, message);
            }
        };
        let record = match find_object_after_key(api_json, b"getImageTicket") {
            Some(v) => v,
            None => return write_error("get_image_request", "parse_error", "missing image ticket result"),
        };
        let is_mirror = selected_base(req) == MIRROR;
        let ticket = match extract_json_string(record, b"ticket") {
            Some(v) if !v.is_empty() && v.len() <= 4096 && v.iter().all(|byte| byte.is_ascii_graphic()) => v,
            _ => return write_error("get_image_request", "parse_error", "missing image ticket"),
        };
        if extract_json_string(record, b"kid") != Some(kid) {
            return write_error("get_image_request", "parse_error", "image ticket identity mismatch");
        }
        // Keiyoushi, Hyperion and Kotatsu never trust the ticket response URL;
        // they request {base}/api/image/{kid} with the ticket. The provider can
        // change its CDN host at any time, so the page URL is the stable contract.
        Some((if is_mirror { MIRROR_IMAGE_BASE } else { IMAGE_BASE }, kid, ticket))
    } else { None };
    let payload = payload_buf();
    let mut c = 0usize;
    let ok = if let Some((cdn, image_path, ticket)) = ticket_response {
        write_bytes(payload, &mut c, br#"{"url":""#)
            && write_bytes(payload, &mut c, cdn)
            && append_json_escaped(payload, &mut c, image_path)
            && write_bytes(payload, &mut c, br#"","headers":{"X-Image-Ticket":""#)
            && append_json_unescaped_then_escaped(payload, &mut c, ticket)
            && write_bytes(payload, &mut c, br#""}"#)
            // The website's ticketed image GET distinguishes daily quota (402)
            // from temporary CDN rate limiting (429). The host sends that GET.
            && (!koma_source_sdk::source_protocol::feature(req, b"source_image_response_errors_v1")
                || write_bytes(payload, &mut c, br#","responseErrors":{"402":"image_quota_exhausted","429":"rate_limited"}"#))
            && write_bytes(payload, &mut c, b"}")
    } else {
        // Covers and unrelated URLs retain the existing request contract.
        write_bytes(payload, &mut c, br#"{"url":""#)
            && append_json_escaped(payload, &mut c, url)
            && write_bytes(payload, &mut c, br#"","headers":{"accept":"image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8","referer":""#)
            && write_bytes(payload, &mut c, selected_base(req))
            && write_bytes(payload, &mut c, br#"/"}}"#)
    };
    if !ok {
        return write_error("get_image_request", "internal_error", "overflow");
    }
    write_success_payload("get_image_request", c)
}

#[no_mangle]
pub extern "C" fn koma_source_init(_manifest_ptr: u32, manifest_len: u32) -> i32 {
    if manifest_len > 0 { 0 } else { -1 }
}

#[no_mangle]
pub extern "C" fn koma_source_info() -> u32 {
    response_buffer().write_source_metadata(&SOURCE_INFO, &SOURCE_CAPS)
}

#[no_mangle]
pub extern "C" fn koma_source_search(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("search", "invalid_request", "empty"),
    };
    log_info(b"komiic search");
    run_search(req)
}

#[no_mangle]
pub extern "C" fn koma_source_get_manga(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_manga", "invalid_request", "empty"),
    };
    log_info(b"komiic get_manga");
    run_get_manga(req)
}

koma_source_sdk::koma_source_chapter_export!("komiic", run_get_chapters, write_chapter_error);

#[no_mangle]
pub extern "C" fn koma_source_get_pages(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_pages", "invalid_request", "empty"),
    };
    log_info(b"komiic get_pages");
    run_get_pages(req)
}

#[no_mangle]
pub extern "C" fn koma_source_get_listings(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_listings", "invalid_request", "empty"),
    };
    log_info(b"komiic get_listings");
    run_get_listings(req)
}

#[no_mangle]
pub extern "C" fn koma_source_get_manga_list(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_manga_list", "invalid_request", "empty"),
    };
    log_info(b"komiic get_manga_list");
    run_get_manga_list(req)
}

#[no_mangle]
pub extern "C" fn koma_source_get_filters(req_ptr: u32, req_len: u32) -> u32 {
    let _req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_filters", "invalid_request", "empty"),
    };
    // Keyword search uses a separate GraphQL query that ignores directory filters.
    response_buffer().write_success(
        "get_filters",
        br#"{"useSearchForFilters":false,"filters":[]}"#,
    )
}

#[no_mangle]
pub extern "C" fn koma_source_get_home(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_home", "invalid_request", "empty"),
    };
    log_info(b"komiic get_home");
    run_get_home(req)
}

#[no_mangle]
pub extern "C" fn koma_source_get_image_request(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) {
        Some(v) => v,
        None => return write_error("get_image_request", "invalid_request", "empty"),
    };
    log_info(b"komiic get_image_request");
    run_get_image_request(req)
}

#[no_mangle]
pub extern "C" fn koma_source_free(result_ptr: u32) {
    response_buffer().free(result_ptr)
}

fn run_get_authentication(req: &[u8]) -> u32 {
    session::operation(req, "get_authentication")
}

fn run_authenticate(req: &[u8]) -> u32 {
    session::operation(req, "authenticate")
}

fn run_logout(req: &[u8]) -> u32 {
    session::operation(req, "logout")
}

koma_source_sdk::koma_source_authentication_exports!("komiic");

#[no_mangle]
pub extern "C" fn koma_source_get_settings(req_ptr: u32, req_len: u32) -> u32 {
    let req = match read_request(req_ptr, req_len) { Some(req) => req, None => return write_error("get_settings", "invalid_request", "empty") };
    let p = "{\"settings\":[{\"id\":\"CHAPTER_FILTER\",\"name\":\"章節列表顯示\",\"kind\":\"select\",\"options\":[{\"value\":\"all\",\"label\":\"同時顯示卷和章節\"},{\"value\":\"chapter\",\"label\":\"僅顯示章節\"},{\"value\":\"book\",\"label\":\"僅顯示卷\"}],\"default\":\"all\"},{\"id\":\"preferredMirror\",\"name\":\"首選鏡像\",\"kind\":\"select\",\"options\":[{\"value\":\"https://komiic.com\",\"label\":\"komiic.com\"},{\"value\":\"https://komiic.cc\",\"label\":\"komiic.cc\"}],\"default\":\"https://komiic.com\"}]}".as_bytes();
    payload_buf()[..p.len()].copy_from_slice(p);
    write_ui_payload("get_settings", req, p.len())
}
