#![no_std]

extern crate koma_source_sdk;

use koma_source_sdk::host;
use koma_source_sdk::json_utils::{
    append_json_escaped, append_json_unescaped_then_escaped, extract_json_string, find_subslice,
    json_object_member, request_page_number, write_bytes, write_url_encoded, write_usize,
};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use koma_source_sdk::{build_get_request, FetchError};

const BASE: &[u8] = b"https://www.webtoons.com";
const MOBILE: &[u8] = b"https://m.webtoons.com";
// Keep the language preference only; never pre-accept an age or consent gate.
const EN_COOKIE: &[u8] = b"locale=en";
const SEARCH_REFERER: &[u8] = b"https://www.webtoons.com/en/";
const MOBILE_REFERER: &[u8] = b"https://m.webtoons.com/";
const IMAGE_PAGE_CAP: usize = 512;
// The public all-types search page returns twelve cards per page (observed on
// page 1, page 2, and the final page); the server's section count is total rows.
const SEARCH_PAGE_SIZE: usize = 12;

koma_source_sdk::koma_source_buffers! {
    payload: 384 * 1024,
    http_out: 2 * 1024 * 1024,
    body: 2 * 1024 * 1024,
    http_req: 16 * 1024,
    scratch: 16 * 1024,
}
koma_source_sdk::koma_source_helpers!();

static mut SELECT_BUFFER: [u8; 4096] = [0; 4096];

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.webtoons.koma",
    name: "WEBTOON (English)",
    version: "0.1.15",
    api_version: "0.2",
    language: "en",
    author: "Koma source contributors",
    description: "English-language vertical comics range from translated Korean long-runners to romance, fantasy, and action series that creators publish on CANVAS. Public still-image episodes are readable here. Fast Pass episodes require Coins in the WEBTOON app.",
    content_rating: "unknown",
};

const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    home: false,
    filters: true,
    settings: true,
    credentials: false,
    image_request: true,
};

#[link(wasm_import_module = "koma_host")]
extern "C" {
    #[link_name = "html_select_all"]
    fn host_html_select_all(
        descriptor: i32,
        selector_ptr: *const u8,
        selector_len: u32,
        out_ptr: *mut u8,
        out_cap: u32,
    ) -> i32;
}

fn html_select_all(descriptor: i32, selector: &[u8], output: &mut [u8]) -> i32 {
    unsafe {
        host_html_select_all(
            descriptor,
            selector.as_ptr(),
            selector.len() as u32,
            output.as_mut_ptr(),
            output.len() as u32,
        )
    }
}

fn close_html_descriptors(descriptors: &[u8], start: usize, end: usize) {
    for index in start..end {
        let offset = index * 4;
        let raw = i32::from_le_bytes([
            descriptors[offset],
            descriptors[offset + 1],
            descriptors[offset + 2],
            descriptors[offset + 3],
        ]);
        if raw > 0 {
            let _ = host::html_close(host::HtmlDescriptor::from_raw(raw));
        }
    }
}

fn request(url: &[u8], referer: &[u8]) -> Result<usize, FetchError> {
    let req_len = build_get_request(
        http_req_buf(),
        url,
        Some(referer),
        &[
            (b"Cookie", EN_COOKIE),
            (b"Accept-Language", b"en-US,en;q=0.9"),
        ],
    )
    .ok_or(FetchError::Network)?;
    let response_len = host::http_request(&http_req_buf()[..req_len], http_out())
        .map_err(|_| FetchError::Network)?;
    decode_json_body(&http_out()[..response_len])
}

fn append_slice<'a>(out: &'a mut [u8], cursor: &mut usize, bytes: &[u8]) -> bool {
    write_bytes(out, cursor, bytes)
}

fn attr(descriptor: host::HtmlDescriptor, key: &[u8], dst: &mut [u8]) -> Option<usize> {
    host::html_attr(descriptor, key, dst).ok()
}

fn text(descriptor: host::HtmlDescriptor, dst: &mut [u8]) -> Option<usize> {
    host::html_text(descriptor, dst).ok()
}

fn element_text(parent: host::HtmlDescriptor, selector: &[u8], dst: &mut [u8]) -> Option<usize> {
    let selected = host::html_select(parent, selector).ok()?;
    let value = text(selected, dst);
    let _ = host::html_close(selected);
    value
}

fn digits(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit)
}

fn host_matches_domain(host: &[u8], domain: &[u8]) -> bool {
    host.eq_ignore_ascii_case(domain)
        || (host.len() > domain.len()
            && host[host.len() - domain.len() - 1] == b'.'
            && host[host.len() - domain.len()..].eq_ignore_ascii_case(domain))
}

fn allowed_image_url(url: &[u8]) -> bool {
    let Some(rest) = url.strip_prefix(b"https://") else {
        return false;
    };
    let authority_end = rest
        .iter()
        .position(|byte| matches!(byte, b'/' | b'?' | b'#'))
        .unwrap_or(rest.len());
    let mut authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains(&b'@') {
        return false;
    }
    // Only accept the normal HTTPS port; do not interpret credentials or
    // arbitrary port text as part of an allow-listed hostname.
    if authority.ends_with(b":443") {
        authority = &authority[..authority.len() - 4];
    } else if authority.contains(&b':') {
        return false;
    }
    host_matches_domain(authority, b"pstatic.net")
        || host_matches_domain(authority, b"webtoons.com")
}

// Parse the whole decimal value, without prefix parsing or saturation.
fn strict_usize(bytes: &[u8]) -> Option<usize> {
    let bytes = trim_ascii(bytes);
    if !digits(bytes) { return None; }
    let mut value = 0usize;
    for &byte in bytes {
        value = value.checked_mul(10)?.checked_add((byte - b'0') as usize)?;
    }
    Some(value)
}

fn episode_string<'a>(episode: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let raw = json_object_member(episode, key)?;
    if raw.len() < 2 || raw.first() != Some(&b'"') || raw.last() != Some(&b'"') {
        return None;
    }
    Some(&raw[1..raw.len() - 1])
}

// Decode a JSON string's contents without allocating a title-sized buffer.
// This is metadata interpretation only; the existing title output and required
// record checks remain unchanged.
#[derive(Clone, Copy)]
struct TitleChars<'a> { raw: &'a str, pos: usize, failed: bool }
impl<'a> TitleChars<'a> {
    fn new(raw: &'a [u8]) -> Option<Self> {
        Some(Self { raw: core::str::from_utf8(raw).ok()?, pos: 0, failed: false })
    }
    fn hex4(&mut self) -> Option<u32> {
        let bytes = self.raw.as_bytes().get(self.pos..self.pos + 4)?;
        let mut n = 0;
        for &b in bytes {
            n = n * 16 + match b {
                b'0'..=b'9' => (b - b'0') as u32,
                b'a'..=b'f' => (b - b'a' + 10) as u32,
                b'A'..=b'F' => (b - b'A' + 10) as u32,
                _ => return None,
            };
        }
        self.pos += 4;
        Some(n)
    }
    fn next(&mut self) -> Option<char> {
        if self.failed || self.pos == self.raw.len() { return None; }
        let result = (|| {
            let c = self.raw[self.pos..].chars().next()?;
            self.pos += c.len_utf8();
            if c != '\\' { return (c >= ' ' && c != '"').then_some(c); }
            let escape = *self.raw.as_bytes().get(self.pos)?;
            self.pos += 1;
            Some(match escape {
                b'"' => '"', b'\\' => '\\', b'/' => '/',
                b'b' => '\u{8}', b'f' => '\u{c}', b'n' => '\n', b'r' => '\r', b't' => '\t',
                b'u' => {
                    let mut cp = self.hex4()?;
                    if (0xd800..=0xdbff).contains(&cp) {
                        if self.raw.as_bytes().get(self.pos..self.pos + 2)? != b"\\u" { return None; }
                        self.pos += 2;
                        let low = self.hex4()?;
                        if !(0xdc00..=0xdfff).contains(&low) { return None; }
                        cp = 0x10000 + ((cp - 0xd800) << 10) + low - 0xdc00;
                    }
                    char::from_u32(cp)?
                }
                _ => return None,
            })
        })();
        if result.is_none() { self.failed = true; }
        result
    }
    fn peek(&self) -> Option<char> { let mut copy = *self; copy.next() }
    fn spaces(&mut self) {
        while self.peek().map(|c| c.is_ascii_whitespace()).unwrap_or(false) { self.next(); }
    }
}

fn title_number_span(title: &[u8]) -> Option<&[u8]> {
    let mut scan = TitleChars::new(title)?;
    let mut valid = scan;
    while valid.next().is_some() {}
    if valid.failed { return None; }
    let mut word_before = false;
    while let Some(c) = scan.peek() {
        if !word_before {
            // Explicit English episode/chapter markers from the primary
            // consumer, not arbitrary digits or the internal episode number.
            for marker in ["episode", "chapter", "ep", "ch"] {
                let mut cur = scan;
                if !marker.chars().all(|m| cur.next().map(|x| x.eq_ignore_ascii_case(&m)).unwrap_or(false)) { continue; }
                cur.spaces();
                if cur.peek() == Some('.') { cur.next(); }
                cur.spaces();
                let start = cur.pos;
                if !cur.peek().map(|x| x.is_ascii_digit()).unwrap_or(false) { continue; }
                while cur.peek().map(|x| x.is_ascii_digit()).unwrap_or(false) { cur.next(); }
                if cur.peek() == Some('.') {
                    cur.next();
                    if !cur.peek().map(|x| x.is_ascii_digit()).unwrap_or(false) { continue; }
                    while cur.peek().map(|x| x.is_ascii_digit()).unwrap_or(false) { cur.next(); }
                }
                if cur.peek().map(|x| x.is_alphanumeric() || x == '_' || x == '.').unwrap_or(false) { continue; }
                return title.get(start..cur.pos);
            }
        }
        scan.next();
        word_before = c.is_alphanumeric() || c == '_';
    }
    None
}

fn append_title_chapter_number(out: &mut [u8], cursor: &mut usize, title: &[u8]) -> bool {
    match title_number_span(title) {
        Some(number) => write_bytes(out, cursor, b"\"")
            && append_json_unescaped_then_escaped(out, cursor, number)
            && write_bytes(out, cursor, b"\""),
        None => write_bytes(out, cursor, b"null"),
    }
}

// Only objects are supported episode records. Distinguish a normal array end
// from an unknown item, missing separator, trailing comma or unfinished object.
struct EpisodeArray<'a> { data: &'a [u8], pos: usize, first: bool, ended: bool }
impl<'a> EpisodeArray<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        let data = trim_ascii(data);
        if data.first() != Some(&b'[') { return None; }
        Some(Self { data, pos: 1, first: true, ended: false })
    }
    fn skip_space(&mut self) {
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn next(&mut self) -> Result<Option<&'a [u8]>, ()> {
        if self.ended { return Ok(None); }
        self.skip_space();
        if self.data.get(self.pos) == Some(&b']') {
            self.pos += 1;
            self.skip_space();
            if self.pos != self.data.len() { return Err(()); }
            self.ended = true;
            return Ok(None);
        }
        if !self.first {
            if self.data.get(self.pos) != Some(&b',') { return Err(()); }
            self.pos += 1;
            self.skip_space();
        }
        if self.data.get(self.pos) != Some(&b'{') { return Err(()); }
        self.first = false;
        let start = self.pos;
        let mut depth = 0usize;
        let mut quoted = false;
        while self.pos < self.data.len() {
            let byte = self.data[self.pos];
            if quoted {
                if byte == b'\\' {
                    self.pos += 1;
                    if self.pos >= self.data.len() { return Err(()); }
                } else if byte == b'"' { quoted = false; }
            } else {
                match byte {
                    b'"' => quoted = true,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        if depth == 0 { return Err(()); }
                        depth -= 1;
                        if depth == 0 {
                            if byte != b'}' { return Err(()); }
                            self.pos += 1;
                            return Ok(Some(&self.data[start..self.pos]));
                        }
                    },
                    _ => {},
                }
            }
            self.pos += 1;
        }
        Err(())
    }
}

fn parse_usize(bytes: &[u8]) -> usize {
    let mut value = 0usize;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            break;
        }
        value = value
            .saturating_mul(10)
            .saturating_add((byte - b'0') as usize);
    }
    value
}

fn number_after<'a>(url: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let key_pos = find_subslice(url, key)? + key.len();
    let start = key_pos;
    let mut end = start;
    while end < url.len() && url[end].is_ascii_digit() {
        end += 1;
    }
    (end > start).then_some(&url[start..end])
}

fn normalize_url(url: &[u8], output: &mut [u8]) -> Option<usize> {
    let mut c = 0;
    if url.starts_with(b"https://") || url.starts_with(b"http://") {
        append_slice(output, &mut c, url).then_some(())?;
    } else if url.starts_with(b"//") {
        append_slice(output, &mut c, b"https:").then_some(())?;
        append_slice(output, &mut c, url).then_some(())?;
    } else if url.starts_with(b"/") {
        append_slice(output, &mut c, BASE).then_some(())?;
        append_slice(output, &mut c, url).then_some(())?;
    } else {
        append_slice(output, &mut c, BASE).then_some(())?;
        append_slice(output, &mut c, b"/").then_some(())?;
        append_slice(output, &mut c, url).then_some(())?;
    }
    Some(c)
}

// Extract the path below /en/ from a source page URL and preserve it verbatim.
fn route_from_url(url: &[u8]) -> Option<&[u8]> {
    let marker = find_subslice(url, b"/en/")? + 4;
    let mut end = marker;
    while end < url.len() && url[end] != b'?' && url[end] != b'#' {
        end += 1;
    }
    let path = &url[marker..end];
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

fn title_number_from_url(url: &[u8]) -> Option<&[u8]> {
    let value = number_after(url, b"title_no=")?;
    digits(value).then_some(value)
}

fn manga_id_parts(id: &[u8]) -> Option<(&[u8], &[u8])> {
    let rest = id.strip_prefix(b"manga:webtoons:")?;
    let split = rest.iter().position(|b| *b == b':')?;
    let title_no = &rest[..split];
    let route = &rest[split + 1..];
    if !digits(title_no) || route.is_empty() || !route.ends_with(b"/list") {
        return None;
    }
    Some((title_no, route))
}

fn chapter_id_parts(id: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let rest = id.strip_prefix(b"chapter:webtoons:")?;
    let mut split = rest.splitn(3, |b| *b == b':');
    let title_no = split.next()?;
    let episode_no = split.next()?;
    let route = split.next()?;
    if !digits(title_no) || !digits(episode_no) || route.is_empty() || !route.ends_with(b"/list") {
        return None;
    }
    Some((title_no, episode_no, route))
}

fn viewer_url(
    title_no: &[u8],
    episode_no: &[u8],
    route: &[u8],
    output: &mut [u8],
) -> Option<usize> {
    let base_path = route.strip_suffix(b"/list")?;
    let mut c = 0;
    append_slice(output, &mut c, BASE).then_some(())?;
    append_slice(output, &mut c, b"/en/").then_some(())?;
    append_slice(output, &mut c, base_path).then_some(())?;
    append_slice(output, &mut c, b"/episode/viewer?title_no=").then_some(())?;
    append_slice(output, &mut c, title_no).then_some(())?;
    append_slice(output, &mut c, b"&episode_no=").then_some(())?;
    append_slice(output, &mut c, episode_no).then_some(())?;
    Some(c)
}

fn category_filters_supported(r: &[u8]) -> bool {
    json_object_member(r,b"hostFeatures").map(|v| { let v=trim_ascii(v); if !v.starts_with(b"[") || !v.ends_with(b"]") { return false; } let mut scoped=false; let mut empty=false; for x in v[1..v.len()-1].split(|c|*c==b',') { let x=trim_ascii(x); scoped|=x==br#""source_filter_scope_header_v1""#;empty|=x==br#""source_filter_search_without_query_v1""#; } scoped && empty }).unwrap_or(false)
}
fn search_category(r: &[u8]) -> Result<&'static [u8], &'static str> {
    if !category_filters_supported(r) { return Ok(b"all"); }
    let f=json_object_member(r,b"args").and_then(|a|json_object_member(a,b"filters"));
    let v=f.and_then(|f|json_object_member(f,b"searchType"));
    match v { None|Some(b"null")|Some(br#""all""#)=>Ok(b"all"), Some(br#""originals""#)=>Ok(b"originals"), Some(br#""canvas""#)=>Ok(b"canvas"), _=>Err("invalid search type") }
}
fn category_url(query: &[u8], category: &[u8], page: usize, out: &mut [u8]) -> Option<usize> {
    let mut c=0;append_slice(out,&mut c,BASE).then_some(())?;append_slice(out,&mut c,b"/en/search/").then_some(())?;append_slice(out,&mut c,category).then_some(())?;append_slice(out,&mut c,b"?keyword=").then_some(())?;write_url_encoded(out,&mut c,query).then_some(())?;if page>1 { append_slice(out,&mut c,b"&page=").then_some(())?;write_usize(out,&mut c,page).then_some(())?; } Some(c)
}
fn category_link_matches(href: &[u8], query: &[u8], category: &[u8], page: usize) -> bool {
    let raw=href.strip_prefix(BASE).unwrap_or(href);
    let Some(rest)=raw.strip_prefix(b"/en/search/").and_then(|v|v.strip_prefix(category)).and_then(|v|v.strip_prefix(b"?keyword=")) else {return false};
    let end=rest.iter().position(|b|*b==b'&').unwrap_or(rest.len());let suffix=&rest[end..];
    if page==1 {if !suffix.is_empty(){return false}} else if suffix.strip_prefix(b"&page=").and_then(strict_usize)!=Some(page){return false}
    let mut decoded=[0u8;8192];let mut i=0;let mut n=0;
    while i<end { let c=match rest[i] { b'+'=>{i+=1;b' '},b'%'=>{if i+2>=end{return false} let hex=|x:u8|->Option<u8>{match x{b'0'..=b'9'=>Some(x-b'0'),b'a'..=b'f'=>Some(x-b'a'+10),b'A'..=b'F'=>Some(x-b'A'+10),_=>None}};let Some(a)=hex(rest[i+1]) else{return false};let Some(b)=hex(rest[i+2]) else{return false};i+=3;a*16+b},x=>{i+=1;x}};if n>=decoded.len(){return false}decoded[n]=c;n+=1; }
    &decoded[..n]==query
}
fn search_url(query: &[u8], page: usize, output: &mut [u8]) -> Option<usize> {
    let mut c = 0;
    append_slice(output, &mut c, BASE).then_some(())?;
    append_slice(output, &mut c, b"/en/search?keyword=").then_some(())?;
    write_url_encoded(output, &mut c, query).then_some(())?;
    append_slice(output, &mut c, b"&page=").then_some(())?;
    write_usize(output, &mut c, page).then_some(())?;
    Some(c)
}

fn write_search_item(out: &mut [u8], cursor: &mut usize, item: host::HtmlDescriptor, req: &[u8]) -> bool {
    let mut href = [0u8; 2048];
    let Some(href_len) = attr(item, b"href", &mut href) else {
        return false;
    };
    let mut absolute_href = [0u8; 2048];
    let Some(absolute_href_len) = normalize_url(&href[..href_len], &mut absolute_href) else {
        return false;
    };
    let href = &absolute_href[..absolute_href_len];
    let Some(title_no) = title_number_from_url(href) else {
        return false;
    };
    let Some(route) = route_from_url(href) else {
        return false;
    };

    let mut title = [0u8; 1024];
    let Some(title_len) =
        element_text(item, b".title", &mut title).or_else(|| text(item, &mut title))
    else {
        return false;
    };
    let mut author = [0u8; 512];
    let author_len = element_text(item, b".author", &mut author).unwrap_or(0);

    let mut cover = [0u8; 2048];
    let cover_len = if let Ok(img) = host::html_select(item, b"img") {
        let mut n = attr(img, b"src", &mut cover).or_else(|| attr(img, b"data-src", &mut cover));
        let _ = host::html_close(img);
        if n.unwrap_or(0) == 0 {
            if let Ok(img) = host::html_select(item, b"img") {
                n = attr(img, b"data-src", &mut cover);
                let _ = host::html_close(img);
            }
        }
        n.unwrap_or(0)
    } else {
        0
    };
    let mut absolute_cover = [0u8; 2048];
    let absolute_cover_len = if cover_len > 0 {
        normalize_url(&cover[..cover_len], &mut absolute_cover).unwrap_or(0)
    } else {
        0
    };

    let ok = append_slice(out, cursor, br#"{"id":"manga:webtoons:"#)
        && append_json_escaped(out, cursor, title_no)
        && append_slice(out, cursor, b":")
        && append_json_escaped(out, cursor, route)
        && append_slice(out, cursor, br#"","title":""#)
        && append_json_escaped(out, cursor, &title[..title_len])
        && append_slice(out, cursor, br#"","cover":{"kind":"url","url":""#)
        && append_json_escaped(out, cursor, &absolute_cover[..absolute_cover_len])
        && append_slice(out, cursor, b"\"},\"authors\":[\"")
        && append_json_escaped(out, cursor, &author[..author_len])
        && append_slice(
            out,
            cursor,
            b"\"],\"status\":\"unknown\",\"contentRating\":\"unknown\",\"sourceTags\":[]",
        );
    if !ok { return false; }
    if !koma_source_sdk::source_protocol::feature(req, koma_source_sdk::list_info::HOST_FEATURE) {
        return append_slice(out, cursor, b"}");
    }
    let mut genre = [0u8; 97];
    let genre_len = element_text(item, b".genre", &mut genre).unwrap_or(0);
    if genre_len > 0 && genre_len <= 96 {
        let tags = [&genre[..genre_len]];
        let author_text = &author[..author_len];
        if author_len > 0 && author_text != &title[..title_len] {
            let _ = koma_source_sdk::list_info::append(out, cursor, req, &[
                koma_source_sdk::list_info::ListInfo::Text { text: author_text, label: None },
                koma_source_sdk::list_info::ListInfo::Tags { items: &tags },
            ]);
        } else {
            let _ = koma_source_sdk::list_info::append(out, cursor, req, &[
                koma_source_sdk::list_info::ListInfo::Tags { items: &tags },
            ]);
        }
    }
    append_slice(out, cursor, b"}")
}

// Decode into a distinct bounded buffer, not the WAMR stack or URL scratch.
static mut SEARCH_QUERY: [u8; 8192] = [0; 8192];
fn run_search(req: &[u8]) -> u32 {
    let query = extract_json_string(req, b"query").unwrap_or(b"");
    let decoded = unsafe { &mut *core::ptr::addr_of_mut!(SEARCH_QUERY) };
    let query = match koma_source_sdk::plain_text::decode_json_content(query, decoded) {
        Ok(v) => v,
        Err(_) => return write_error("search", "invalid_request", "invalid query"),
    };
    let page = request_page_number(req);
    let category=match search_category(req){Ok(v)=>v,Err(e)=>return write_error("search","invalid_request",e)};
    if category!=b"all" {
        let raw=json_object_member(req,b"args").and_then(|a|json_object_member(a,b"page")).and_then(|p|json_object_member(p,b"cursor"));
        match raw { None|Some(b"null")=>(),Some(v) if v.len()>=2 && v[0]==b'"' && v[v.len()-1]==b'"' && strict_usize(&v[1..v.len()-1]).filter(|n|*n>0)==Some(page)=>(),_=>return write_error("search","invalid_cursor","invalid search cursor") }
    }
    let mut url = [0u8; 8192];
    let url_len=if category==b"all" { search_url(query,page,&mut url) } else { category_url(query,category,page,&mut url) };
    let Some(url_len) = url_len else {
        return write_error("search", "invalid_request", "search URL is too long");
    };
    let body_len = match request(&url[..url_len], SEARCH_REFERER) {
        Ok(n) => n,
        Err(e) => {
            return write_error(
                "search",
                koma_source_sdk::fetch_error_code(e).0,
                match e {
                    FetchError::NotFound => "search page not found",
                    FetchError::RateLimit => "provider rate limited search",
                    FetchError::ClientError => "provider rejected search request",
                    FetchError::ServerError => "provider search service failed",
                    _ => "unable to fetch WEBTOON search page",
                },
            )
        }
    };
    let doc = match host::html_parse(&body_buf()[..body_len]) {
        Ok(doc) => doc,
        Err(_) => {
            return write_error(
                "search",
                "parse_error",
                "WEBTOON search HTML could not be parsed",
            )
        }
    };
    let out = payload_buf();
    let mut c = 0;
    let mut count = 0usize;
    if !write_bytes(out, &mut c, br#"{"items":["#) {
        let _ = host::html_close(doc);
        return write_error("search", "internal_error", "response buffer overflow");
    }
    let selected_count = html_select_all(doc.raw(), b".webtoon_list li a", unsafe {
        &mut *core::ptr::addr_of_mut!(SELECT_BUFFER)
    });
    if selected_count < 0 {
        let _ = host::html_close(doc);
        return write_error(
            "search",
            "parse_error",
            "WEBTOON search results could not be selected",
        );
    }
    let descriptors = unsafe { &*core::ptr::addr_of!(SELECT_BUFFER) };
    if selected_count as usize > descriptors.len() / 4 {
        let _ = host::html_close(doc);
        return write_error(
            "search",
            "result_limit",
            "WEBTOON search returned more card descriptors than this source can safely process",
        );
    }
    let max = selected_count as usize;
    let mut serialization_failed = false;
    let mut failed_at = 0usize;
    let mut out_of_room = false;
    for i in 0..max {
        let off = i * 4;
        let raw = i32::from_le_bytes([
            descriptors[off],
            descriptors[off + 1],
            descriptors[off + 2],
            descriptors[off + 3],
        ]);
        if raw <= 0 {
            serialization_failed = true;
            failed_at = i + 1;
            break;
        }
        let item = host::HtmlDescriptor::from_raw(raw);
        let item_start = c;
        if count > 0 && !write_bytes(out, &mut c, b",") {
            let _ = host::html_close(item);
            serialization_failed = true;
            failed_at = i + 1;
            out_of_room = true;
            break;
        }
        if write_search_item(out, &mut c, item, req) {
            count += 1;
        } else {
            c = item_start;
            serialization_failed = true;
            failed_at = i + 1;
            let _ = host::html_close(item);
            break;
        }
        let _ = host::html_close(item);
    }
    if serialization_failed {
        for i in failed_at..max {
            let off = i * 4;
            let raw = i32::from_le_bytes([
                descriptors[off],
                descriptors[off + 1],
                descriptors[off + 2],
                descriptors[off + 3],
            ]);
            if raw > 0 {
                let _ = host::html_close(host::HtmlDescriptor::from_raw(raw));
            }
        }
        let _ = host::html_close(doc);
        return write_error(
            "search",
            if out_of_room {
                "result_limit"
            } else {
                "parse_error"
            },
            if out_of_room {
                "WEBTOON search response exceeds the source output buffer"
            } else {
                "a WEBTOON search result could not be parsed safely"
            },
        );
    }
    if category != b"all" {
        let tab=match host::html_select(doc,b"a.snb_tab[aria-current=page]") { Ok(v)=>v,Err(_)=>{let _=host::html_close(doc);return write_error("search","parse_error","search category missing");} };
        let mut h=[0u8;8192];let hn=attr(tab,b"href",&mut h);let _=host::html_close(tab);
        if !hn.map_or(false,|n|category_link_matches(&h[..n],query,category,1)) { let _=host::html_close(doc);return write_error("search","parse_error","search category identity mismatch"); }
        if count==0 {
            match host::html_select(doc,b".no_data") { Ok(v)=>{let _=host::html_close(v);},Err(_)=>{let _=host::html_close(doc);return write_error("search","parse_error","search empty state missing");} }
        }
    }
    // The all-types search page has no pagination anchors; it provides a
    // section total and 12 visible cards while accepting `page=N` directly.
    let total_items = if category==b"all" {
        match element_text(doc,b".series_count .number",scratch_a()).and_then(|n|strict_usize(&scratch_a()[..n])) {
            Some(total)=>total, None if count==0=>0,
            None=>{ let _=host::html_close(doc);return write_error("search","parse_error","WEBTOON search total could not be read; refusing to claim a terminal page"); }
        }
    } else { 0 };
    let has_next = if category==b"all" { count > 0 && total_items > page.saturating_mul(SEARCH_PAGE_SIZE) } else {
        match host::html_select(doc,b".list_pagination a.pagination[aria-current=true] + a.pagination, .list_pagination button.next[data-url-to]") {
            Ok(node)=>{
                let mut h=[0u8;8192]; let hlen=attr(node,b"href",&mut h).or_else(||attr(node,b"data-url-to",&mut h)); let _=host::html_close(node);
                if hlen.map_or(false,|n|category_link_matches(&h[..n],query,category,page.saturating_add(1))) { true } else { let _=host::html_close(doc);return write_error("search","parse_error","search next link mismatch"); }
            },
            Err(_)=>false,
        }
    };
    let _ = host::html_close(doc);
    if !write_bytes(out, &mut c, br#"],"page":{"nextCursor":"#) {
        return write_error("search", "internal_error", "response buffer overflow");
    }
    if has_next {
        if !write_bytes(out, &mut c, b"\"")
            || !write_usize(out, &mut c, page.saturating_add(1))
            || !write_bytes(out, &mut c, b"\"")
        {
            return write_error("search", "internal_error", "response buffer overflow");
        }
    } else if !write_bytes(out, &mut c, b"null") {
        return write_error("search", "internal_error", "response buffer overflow");
    }
    if !write_bytes(
        out,
        &mut c,
        if has_next {
            br#","hasMore":true}}"#
        } else {
            br#","hasMore":false}}"#
        },
    ) {
        return write_error("search", "internal_error", "response buffer overflow");
    }
    write_success_payload("search", c)
}

fn run_get_manga(req: &[u8]) -> u32 {
    let id = extract_json_string(req, b"mangaId").unwrap_or(b"");
    let Some((title_no, route)) = manga_id_parts(id) else {
        return write_error(
            "get_manga",
            "invalid_id",
            "expected WEBTOON manga ID with title number and route",
        );
    };
    let mut url = [0u8; 4096];
    let mut uc = 0;
    if !append_slice(&mut url, &mut uc, BASE)
        || !append_slice(&mut url, &mut uc, b"/en/")
        || !append_slice(&mut url, &mut uc, route)
        || !append_slice(&mut url, &mut uc, b"?title_no=")
        || !append_slice(&mut url, &mut uc, title_no)
    {
        return write_error("get_manga", "invalid_id", "WEBTOON route is too long");
    }
    let body_len = match request(&url[..uc], SEARCH_REFERER) {
        Ok(n) => n,
        Err(error) => {
            let (code, message) = koma_source_sdk::fetch_error_code(error);
            return write_error("get_manga", code, message);
        }
    };
    let doc = match host::html_parse(&body_buf()[..body_len]) {
        Ok(doc) => doc,
        Err(_) => {
            return write_error(
                "get_manga",
                "parse_error",
                "WEBTOON detail HTML could not be parsed",
            )
        }
    };
    let mut title = [0u8; 1024];
    let title_len = element_text(doc, b"h1.subj, h3.subj", &mut title).unwrap_or(0);
    if title_len == 0 {
        let _ = host::html_close(doc);
        return write_error(
            "get_manga",
            "not_found",
            "public WEBTOON title was not found",
        );
    }
    let title_text = trim_ascii(&title[..title_len]);
    let mut author = [0u8; 512];
    let author_len = element_text(
        doc,
        b".detail_header .info .author:nth-of-type(1)",
        &mut author,
    )
    .or_else(|| element_text(doc, b".detail_header .info .author_area", &mut author))
    .unwrap_or(0);
    let author_text = trim_ascii(&author[..author_len]);
    let mut description = [0u8; 4096];
    let desc_len = element_text(doc, b"#_asideDetail p.summary", &mut description).unwrap_or(0);
    let description_text = trim_ascii(&description[..desc_len]);
    let mut cover = [0u8; 2048];
    let mut cover_len =
        if let Ok(meta) = host::html_select(doc, b"head meta[property=\"og:image\"]") {
            let n = attr(meta, b"content", &mut cover).unwrap_or(0);
            let _ = host::html_close(meta);
            n
        } else {
            0
        };
    if cover_len == 0 {
        if let Ok(img) = host::html_select(doc, b".detail_header .thmb img") {
            cover_len = attr(img, b"src", &mut cover).unwrap_or(0);
            let _ = host::html_close(img);
        }
    }
    let mut status = [0u8; 128];
    let status_len = element_text(doc, b"#_asideDetail p.day_info", &mut status).unwrap_or(0);
    let status_text = &status[..status_len];
    let status_value = if find_subslice(status_text, b"COMPLETED").is_some()
        || find_subslice(status_text, b"END").is_some()
    {
        b"completed".as_slice()
    } else if find_subslice(status_text, b"UP").is_some()
        || find_subslice(status_text, b"EVERY").is_some()
    {
        b"ongoing".as_slice()
    } else {
        b"unknown".as_slice()
    };
    let _ = host::html_close(doc);
    let mut absolute_cover = [0u8; 2048];
    let absolute_cover_len = if cover_len > 0 {
        normalize_url(&cover[..cover_len], &mut absolute_cover).unwrap_or(0)
    } else {
        0
    };

    let out = payload_buf();
    let mut c = 0;
    let prefix_ok = write_bytes(out, &mut c, br#"{"manga":{"id":""#)
        && append_json_escaped(out, &mut c, id)
        && write_bytes(out, &mut c, br#"","title":""#)
        && append_json_escaped(out, &mut c, title_text);
    let cover_ok = if absolute_cover_len > 0 {
        write_bytes(out, &mut c, br#"","cover":{"kind":"url","url":""#)
            && append_json_escaped(out, &mut c, &absolute_cover[..absolute_cover_len])
            && write_bytes(out, &mut c, br#""},"authors":[""#)
    } else {
        write_bytes(out, &mut c, br#"","cover":{"kind":"none"},"authors":[""#)
    };
    let ok = prefix_ok
        && cover_ok
        && append_json_escaped(out, &mut c, author_text)
        && write_bytes(out, &mut c, br#""],"status":""#)
        && append_json_escaped(out, &mut c, status_value)
        && write_bytes(
            out,
            &mut c,
            br#"","contentRating":"unknown","description":""#,
        )
        && append_json_escaped(out, &mut c, description_text)
        && write_bytes(
            out,
            &mut c,
            br#"","tags":[],"links":[{"kind":"source","url":""#,
        )
        && append_json_escaped(out, &mut c, &url[..uc])
        && write_bytes(out, &mut c, br#""}]}}"#);
    if !ok {
        return write_error("get_manga", "internal_error", "response buffer overflow");
    }
    write_success_payload("get_manga", c)
}

fn run_get_chapters(req: &[u8]) -> u32 {
    // Preserve this source's established API order and stable IDs. The reference
    // reverses its list after assigning indices; adopting that reversal would change
    // Koma's existing directory contract, so only explicit numbering is ported.
    let sequential = setting_enabled(req,b"useSequentialNumbering");
    let id = extract_json_string(req, b"mangaId").unwrap_or(b"");
    let Some((title_no, route)) = manga_id_parts(id) else {
        return write_error(
            "get_chapters",
            "invalid_id",
            "expected WEBTOON manga ID with title number and route",
        );
    };
    let kind = if route.starts_with(b"canvas/") {
        b"canvas".as_slice()
    } else {
        b"webtoon".as_slice()
    };
    let requested_cursor = json_object_member(req, b"args")
        .and_then(|args| json_object_member(args, b"page"))
        .and_then(|page| json_object_member(page, b"cursor"));
    let cursor_bytes = match requested_cursor {
        None | Some(b"null") => b"0".as_slice(),
        Some(value) => {
            let raw = if value.len() >= 2 && value[0] == b'"' && value[value.len() - 1] == b'"' {
                &value[1..value.len() - 1]
            } else {
                value
            };
            if !digits(raw) {
                return write_error(
                    "get_chapters",
                    "invalid_cursor",
                    "expected a numeric WEBTOON episode cursor",
                );
            }
            raw
        }
    };
    let cursor_value = parse_usize(cursor_bytes);
    if sequential && cursor_value != 0 {
        return write_error("get_chapters","invalid_cursor","sequential numbering requires a fresh complete catalogue request");
    }
    let mut url = [0u8; 2048];
    let mut uc = 0;
    let mut ok = append_slice(&mut url, &mut uc, MOBILE)
        && append_slice(&mut url, &mut uc, b"/api/v1/")
        && append_slice(&mut url, &mut uc, kind)
        && append_slice(&mut url, &mut uc, b"/")
        && append_slice(&mut url, &mut uc, title_no)
        && append_slice(&mut url, &mut uc, b"/episodes?pageSize=")
        && append_slice(&mut url, &mut uc, if sequential { b"99999".as_slice() } else { b"100" });
    if ok && kind == b"canvas" {
        ok = append_slice(&mut url, &mut uc, b"&readingLanguageCode=en");
    }
    if ok && cursor_value > 0 {
        ok = append_slice(&mut url, &mut uc, b"&cursor=")
            && append_slice(&mut url, &mut uc, cursor_bytes);
    }
    if !ok {
        return write_error("get_chapters", "invalid_id", "WEBTOON title ID is too long");
    }
    let body_len = match request(&url[..uc], MOBILE_REFERER) {
        Ok(n) => n,
        Err(error) => {
            let (code, message) = koma_source_sdk::fetch_error_code(error);
            return write_error("get_chapters", code, message);
        }
    };
    let body = &body_buf()[..body_len];
    let result = match json_object_member(body, b"result") {
        Some(value) => value,
        None => {
            return write_error(
                "get_chapters",
                "parse_error",
                "WEBTOON episode response has no result object",
            )
        }
    };
    let next_cursor_raw = match json_object_member(result, b"nextCursor") {
        Some(value) => value,
        None => {
            return write_error(
                "get_chapters",
                "parse_error",
                "WEBTOON episode response has no pagination cursor",
            )
        }
    };
    let next_cursor_bytes = if next_cursor_raw == b"null" {
        b"0".as_slice()
    } else {
        let raw = if next_cursor_raw.len() >= 2
            && next_cursor_raw[0] == b'"'
            && next_cursor_raw[next_cursor_raw.len() - 1] == b'"'
        {
            &next_cursor_raw[1..next_cursor_raw.len() - 1]
        } else {
            next_cursor_raw
        };
        if !digits(raw) {
            return write_error(
                "get_chapters",
                "parse_error",
                "WEBTOON episode cursor is malformed",
            );
        }
        raw
    };
    let next_cursor = parse_usize(next_cursor_bytes);
    if sequential && next_cursor != 0 {
        return write_error("get_chapters","pagination_error","sequential numbering requires the complete provider catalogue; no partial list was returned");
    }
    let mut episodes = match json_object_member(result, b"episodeList").and_then(EpisodeArray::new) {
        Some(it) => it,
        None => {
            return write_error(
                "get_chapters",
                "parse_error",
                "WEBTOON episode response has no episodeList",
            )
        }
    };
    let out = payload_buf();
    let mut c = 0;
    if !write_bytes(out, &mut c, br#"{"items":["#) {
        return write_error("get_chapters", "internal_error", "response buffer overflow");
    }
    let mut count = 0usize;
    loop {
        let episode = match episodes.next() {
            Ok(Some(episode)) => episode,
            Ok(None) => break,
            Err(()) => return write_error("get_chapters", "parse_error", "WEBTOON episodeList contains an unsupported or incomplete record; no partial list was returned"),
        };
        if !sequential && count >= 100 {
            return write_error(
                "get_chapters",
                "pagination_error",
                "WEBTOON returned more than pageSize=100 episodes; refusing to emit a partial page",
            );
        }
        let Some(viewer_link) = episode_string(episode, b"viewerLink") else {
            return write_error(
                "get_chapters",
                "parse_error",
                "episode record lacks viewerLink; refusing to return a partial chapter list",
            );
        };
        let Some(episode_no) = number_after(viewer_link, b"episode_no=") else {
            return write_error(
                "get_chapters",
                "parse_error",
                "episode viewerLink lacks a stable episode number",
            );
        };
        let Some(title) = episode_string(episode, b"episodeTitle") else {
            return write_error(
                "get_chapters",
                "parse_error",
                "episode record lacks episodeTitle; refusing to return a partial chapter list",
            );
        };
        if count > 0 && !write_bytes(out, &mut c, b",") {
            return write_error("get_chapters", "internal_error", "response buffer overflow");
        }
        let item_ok = write_bytes(out, &mut c, br#"{"id":"chapter:webtoons:"#)
            && append_json_escaped(out, &mut c, title_no)
            && write_bytes(out, &mut c, b":")
            && append_json_escaped(out, &mut c, episode_no)
            && write_bytes(out, &mut c, b":")
            && append_json_escaped(out, &mut c, route)
            && write_bytes(out, &mut c, br#"","mangaId":""#)
            && append_json_escaped(out, &mut c, id)
            && write_bytes(out, &mut c, br#"","title":""#)
            && append_json_unescaped_then_escaped(out, &mut c, title)
            && write_bytes(out, &mut c, br#"","chapterNumber":"#)
            && (if sequential { write_usize(out,&mut c,count+1) } else { append_title_chapter_number(out, &mut c, title) })
            && write_bytes(out, &mut c, br#","language":"en"}"#);
        if !item_ok {
            return write_error(
                "get_chapters",
                "internal_error",
                "chapter list exceeds the source response buffer; no partial list was returned",
            );
        }
        count += 1;
    }
    if count == 0 && next_cursor != 0 {
        return write_error(
            "get_chapters",
            "pagination_error",
            "WEBTOON returned an empty page with a nonterminal cursor",
        );
    }
    if next_cursor != 0 && next_cursor <= cursor_value {
        return write_error(
            "get_chapters",
            "pagination_error",
            "WEBTOON returned a repeated or backward episode cursor",
        );
    }
    if !write_bytes(out, &mut c, br#"],"page":{"nextCursor":"#) {
        return write_error("get_chapters", "internal_error", "response buffer overflow");
    }
    if next_cursor == 0 {
        if !write_bytes(out, &mut c, b"null") {
            return write_error("get_chapters", "internal_error", "response buffer overflow");
        }
    } else if !write_bytes(out, &mut c, b"\"")
        || !append_json_escaped(out, &mut c, next_cursor_bytes)
        || !write_bytes(out, &mut c, b"\"")
    {
        return write_error("get_chapters", "internal_error", "response buffer overflow");
    }
    if !write_bytes(
        out,
        &mut c,
        if next_cursor == 0 {
            br#", "hasMore":false}}"#
        } else {
            br#", "hasMore":true}}"#
        },
    ) {
        return write_error("get_chapters", "internal_error", "response buffer overflow");
    }
    write_success_payload("get_chapters", c)
}

// Keep default image bytes; opt-in quality uses the already adopted query-pair adapter.
fn maximum_quality_uri<'a>(uri: &'a [u8], enabled: bool, out: &'a mut [u8]) -> &'a [u8] {
    if !enabled { return uri; }
    let Some(query) = uri.iter().position(|b| *b == b'?') else { return uri; };
    let end = uri.iter().position(|b| *b == b'#').unwrap_or(uri.len());
    if query >= end { return uri; }
    let mut n = query;
    out[..query].copy_from_slice(&uri[..query]);
    let mut first = true;
    for pair in uri[query + 1..end].split(|b| *b == b'&') {
        if pair == b"type=q90" { continue; }
        out[n] = if first { b'?' } else { b'&' }; n += 1;
        out[n..n + pair.len()].copy_from_slice(pair); n += pair.len();
        first = false;
    }
    out[n..n + uri.len() - end].copy_from_slice(&uri[end..]);
    n += uri.len() - end;
    &out[..n]
}
fn setting_enabled(req: &[u8], key: &[u8]) -> bool {
    json_object_member(req,b"settings").and_then(|v|json_object_member(v,key))
        .map(|v|v==b"true" || v==b"\"true\"").unwrap_or(false)
}

fn supports_text_pages(req: &[u8]) -> bool {
    let Some(v)=json_object_member(req,b"hostFeatures") else { return false; };
    let v=trim_ascii(v);
    v.starts_with(b"[") && v.ends_with(b"]") && v[1..v.len()-1].split(|c|*c==b',')
        .any(|v|trim_ascii(v)==b"\"text_page_image_v1\"")
}
// Jsoup .text() treats BR as whitespace. The established host text ABI only
// joins text nodes, so replace BR in a second, notes-only DOM; original images
// retain the original DOM. The existing HTTP buffer suffices: BR removal shrinks
// the body and introduces no additional content-capacity or network policy.
fn note_document(body_len: usize) -> Result<host::HtmlDescriptor,&'static str> {
    let raw=&body_buf()[..body_len]; let out=http_out(); let mut n=0; let mut i=0;
    while i<raw.len() {
        if raw[i]!=b'<' || !matches!(raw.get(i+1),Some(b'a'..=b'z'|b'A'..=b'Z'|b'/'|b'!'|b'?')) {
            if !write_bytes(out,&mut n,&raw[i..i+1]) { return Err("note HTML overflow"); } i+=1; continue;
        }
        let start=i; i+=1; let mut quote=0;
        while i<raw.len() {
            let c=raw[i]; i+=1;
            if quote!=0 { if c==quote { quote=0; } }
            else if c==b'\'' || c==b'"' { quote=c; }
            else if c==b'>' { break; }
        }
        let tag=&raw[start..i]; let end=tag[1..].iter().position(|c|!c.is_ascii_alphanumeric()).unwrap_or(0)+1;
        let piece=if tag[1..end].eq_ignore_ascii_case(b"br") { b" ".as_slice() } else { tag };
        if !write_bytes(out,&mut n,piece) { return Err("note HTML overflow"); }
    }
    host::html_parse(&out[..n]).map_err(|_|"invalid note HTML")
}
fn note_text(doc: host::HtmlDescriptor, selector: &[u8], out: &mut [u8]) -> Result<usize,&'static str> {
    let count=html_select_all(doc.raw(),selector,unsafe { &mut *core::ptr::addr_of_mut!(SELECT_BUFFER) });
    if count<0 { return Err("note selection failed"); }
    let descriptors=unsafe { &*core::ptr::addr_of!(SELECT_BUFFER) };let cap=descriptors.len()/4;
    if count as usize>cap { close_html_descriptors(descriptors,0,cap); return Err("note selection overflow"); }
    let mut n=0;let mut pending=false;
    for i in 0..count as usize {
        let at=i*4;let id=i32::from_le_bytes([descriptors[at],descriptors[at+1],descriptors[at+2],descriptors[at+3]]);
        let node=host::HtmlDescriptor::from_raw(id);let mut text=[0u8;65536];
        let len=host::html_text(node,&mut text);let _=host::html_close(node);
        let len=match len { Ok(v) if v<text.len()=>v, _=>{ close_html_descriptors(descriptors,i+1,count as usize);return Err("note text overflow"); } };
        let value=match core::str::from_utf8(&text[..len]) { Ok(v)=>v,Err(_)=>{ close_html_descriptors(descriptors,i+1,count as usize);return Err("invalid note UTF8"); } };
        if n>0 { pending=true; }
        for ch in value.chars() {
            // Jsoup 1.22.2 text(): invisible soft-hyphen/zero-width-space are omitted; joiners stay.
            if ch=='\u{200b}' || ch=='\u{00ad}' { continue; }
            if matches!(ch, ' '|'\t'|'\n'|'\x0c'|'\r'|'\u{00a0}') { if n>0 { pending=true; } continue; }
            let mut utf8=[0;4];
            if (pending && !write_bytes(out,&mut n,b" ")) || !write_bytes(out,&mut n,ch.encode_utf8(&mut utf8).as_bytes()) {
                close_html_descriptors(descriptors,i+1,count as usize);return Err("note text overflow");
            }
            pending=false;
        }
    }
    Ok(n)
}
// Creator-note text follows Jsoup text(), which retains non-whitespace controls
// such as VT. Escape them as Unicode rather than the legacy generic space fallback.
fn append_note_json(out:&mut [u8], c:&mut usize, text:&[u8]) -> bool {
    const HEX:&[u8]=b"0123456789abcdef";
    for &ch in text {
        if ch<0x20 {
            if !write_bytes(out,c,&[b'\\',b'u',b'0',b'0',HEX[(ch>>4) as usize],HEX[(ch&15) as usize]]) { return false; }
        } else if !koma_source_sdk::json_utils::append_json_escaped_byte(out,c,ch) { return false; }
    }
    true
}
fn append_author_note(body_len:usize,title_no:&[u8],episode_no:&[u8],route:&[u8],index:usize,out:&mut [u8],c:&mut usize) -> Result<(),&'static str> {
    let doc=note_document(body_len)?;let mut note=[0u8;65536];let mut author=[0u8;4096];
    let parsed=(|| {
        let n=note_text(doc,b"div.creator_note p.author_text",&mut note)?;
        if n==0 { return Ok((0,0)); }
        let a=note_text(doc,b"div.creator_note .author_name span",&mut author)?;
        Ok((n,a))
    })();let _=host::html_close(doc);let (n,a)=parsed?;
    if n==0 { return Ok(()); }
    let ok=write_bytes(out,c,b",{\"id\":\"page:webtoons:") && append_json_escaped(out,c,title_no)
        && write_bytes(out,c,b":") && append_json_escaped(out,c,episode_no) && write_bytes(out,c,b":author-note:")
        && append_json_escaped(out,c,route) && write_bytes(out,c,b"\",\"index\":") && write_usize(out,c,index)
        && write_bytes(out,c,b",\"image\":{\"kind\":\"text\",\"text\":{\"template\":\"webtoon-author-notes\",\"heading\":\"Author's Notes from ")
        && append_note_json(out,c,&author[..a]) && write_bytes(out,c,b"\",\"paragraphs\":[\"")
        && append_note_json(out,c,&note[..n]) && write_bytes(out,c,b"\"]}}}");
    if ok { Ok(()) } else { Err("author note payload overflow") }
}

fn run_get_pages(req: &[u8]) -> u32 {
    let id = extract_json_string(req, b"chapterId").unwrap_or(b"");
    let Some((title_no, episode_no, route)) = chapter_id_parts(id) else {
        return write_error(
            "get_pages",
            "invalid_id",
            "expected WEBTOON chapter ID with stable title and episode numbers",
        );
    };
    let mut viewer = [0u8; 4096];
    let Some(viewer_len) = viewer_url(title_no, episode_no, route, &mut viewer) else {
        return write_error(
            "get_pages",
            "invalid_id",
            "unsupported WEBTOON viewer route",
        );
    };
    let body_len = match request(&viewer[..viewer_len], SEARCH_REFERER) {
        Ok(n) => n,
        Err(FetchError::NotFound) => {
            return write_error(
                "get_pages",
                "not_found",
                "public WEBTOON episode is unavailable",
            )
        }
        Err(error) => {
            let (code, message) = koma_source_sdk::fetch_error_code(error);
            return write_error("get_pages", code, message);
        }
    };
    let doc = match host::html_parse(&body_buf()[..body_len]) {
        Ok(doc) => doc,
        Err(_) => {
            return write_error(
                "get_pages",
                "parse_error",
                "WEBTOON episode HTML could not be parsed",
            )
        }
    };
    let out = payload_buf();
    let mut c = 0;
    if !write_bytes(out, &mut c, br#"{"pages":["#) {
        let _ = host::html_close(doc);
        return write_error("get_pages", "internal_error", "response buffer overflow");
    }
    let count = html_select_all(doc.raw(), b"div#_imageList > img", unsafe {
        &mut *core::ptr::addr_of_mut!(SELECT_BUFFER)
    });
    let descriptors = unsafe { &*core::ptr::addr_of!(SELECT_BUFFER) };
    if count < 0 {
        let _ = host::html_close(doc);
        return write_error(
            "get_pages",
            "parse_error",
            "WEBTOON episode images could not be selected",
        );
    }
    let descriptor_capacity = descriptors.len() / 4;
    if count as usize > IMAGE_PAGE_CAP || count as usize > descriptor_capacity {
        close_html_descriptors(descriptors, 0, (count as usize).min(descriptor_capacity));
        let _ = host::html_close(doc);
        return write_error("get_pages", "page_limit", "WEBTOON episode image count exceeds this source's safe output limit; no partial page list was returned");
    }
    let max = if count > 0 { count as usize } else { 0 };
    let mut written = 0usize;
    for i in 0..max {
        let off = i * 4;
        let raw = i32::from_le_bytes([
            descriptors[off],
            descriptors[off + 1],
            descriptors[off + 2],
            descriptors[off + 3],
        ]);
        if raw <= 0 {
            close_html_descriptors(descriptors, i + 1, max);
            let _ = host::html_close(doc);
            return write_error(
                "get_pages",
                "parse_error",
                "WEBTOON image descriptor is invalid; refusing a partial page list",
            );
        }
        let img = host::HtmlDescriptor::from_raw(raw);
        let mut image = [0u8; 4096];
        let image_len = attr(img, b"data-url", &mut image)
            .filter(|n| *n > 0)
            .or_else(|| attr(img, b"src", &mut image))
            .unwrap_or(0);
        let _ = host::html_close(img);
        if image_len == 0 {
            close_html_descriptors(descriptors, i + 1, max);
            let _ = host::html_close(doc);
            return write_error(
                "get_pages",
                "parse_error",
                "WEBTOON image record has no usable URL; refusing a partial page list",
            );
        }
        let mut absolute = [0u8; 4096];
        let Some(absolute_len) = normalize_url(&image[..image_len], &mut absolute) else {
            close_html_descriptors(descriptors, i + 1, max);
            let _ = host::html_close(doc);
            return write_error(
                "get_pages",
                "parse_error",
                "WEBTOON image URL could not be normalized; refusing a partial page list",
            );
        };
        if written > 0 && !write_bytes(out, &mut c, b",") {
            close_html_descriptors(descriptors, i + 1, max);
            let _ = host::html_close(doc);
            return write_error("get_pages", "internal_error", "response buffer overflow");
        }
        let mut quality_uri = [0u8;4096];
        let uri = maximum_quality_uri(&absolute[..absolute_len],setting_enabled(req,b"useMaxQuality"),&mut quality_uri);
        let page_id_ok = write_bytes(out, &mut c, br#"{"id":"page:webtoons:"#)
            && append_json_escaped(out, &mut c, title_no)
            && write_bytes(out, &mut c, b":")
            && append_json_escaped(out, &mut c, episode_no)
            && write_bytes(out, &mut c, b":")
            && write_usize(out, &mut c, written)
            && write_bytes(out, &mut c, b":")
            && append_json_escaped(out, &mut c, route)
            && write_bytes(out, &mut c, br#"","index":"#)
            && write_usize(out, &mut c, written)
            && write_bytes(out, &mut c, b",\"image\":{\"kind\":\"url\",\"url\":\"")
            && append_json_escaped(out, &mut c, uri)
            && write_bytes(out, &mut c, br#""}}"#);
        if !page_id_ok {
            close_html_descriptors(descriptors, i + 1, max);
            let _ = host::html_close(doc);
            return write_error("get_pages", "internal_error", "response buffer overflow");
        }
        written += 1;
    }
    if written == 0 {
        let _ = host::html_close(doc);
        return write_error(
            "get_pages",
            "unsupported_format",
            "no ordinary still images found; MotionToon and locked episodes are not supported",
        );
    }
    if supports_text_pages(req) && setting_enabled(req,b"showAuthorsNotes") {
        if let Err(message)=append_author_note(body_len,title_no,episode_no,route,written,out,&mut c) {
            let _=host::html_close(doc);return write_error("get_pages","parse_error",message);
        }
    }
    let _=host::html_close(doc);
    if !write_bytes(out, &mut c, b"]}") {
        return write_error("get_pages", "internal_error", "response buffer overflow");
    }
    write_success_payload("get_pages", c)
}

fn run_get_image_request(req: &[u8]) -> u32 {
    let image_id = extract_json_string(req, b"sourceImageId")
        .or_else(|| extract_json_string(req, b"pageId"))
        .unwrap_or(b"");
    let mut referer = [0u8; 4096];
    let referer_len = if let Some(rest) = image_id.strip_prefix(b"page:webtoons:") {
        let mut parts = rest.splitn(4, |b| *b == b':');
        let title_no = parts.next().unwrap_or(b"");
        let episode_no = parts.next().unwrap_or(b"");
        let _index = parts.next().unwrap_or(b"");
        let route = parts.next().unwrap_or(b"");
        if !digits(title_no) || !digits(episode_no) || !route.ends_with(b"/list") {
            return write_error(
                "get_image_request",
                "invalid_page_id",
                "WEBTOON page identity is malformed",
            );
        }
        let Some(len) = viewer_url(title_no, episode_no, route, &mut referer) else {
            return write_error(
                "get_image_request",
                "invalid_page_id",
                "unsupported WEBTOON viewer route",
            );
        };
        len
    } else if let Some((title_no, route)) = manga_id_parts(image_id) {
        let mut c = 0;
        if !append_slice(&mut referer, &mut c, BASE)
            || !append_slice(&mut referer, &mut c, b"/en/")
            || !append_slice(&mut referer, &mut c, route)
            || !append_slice(&mut referer, &mut c, b"?title_no=")
            || !append_slice(&mut referer, &mut c, title_no)
        {
            return write_error(
                "get_image_request",
                "invalid_page_id",
                "WEBTOON title route is too long",
            );
        }
        c
    } else {
        return write_error(
            "get_image_request",
            "invalid_page_id",
            "expected a WEBTOON manga or page identity",
        );
    };
    let url = extract_json_string(req, b"url").unwrap_or(b"");
    if !allowed_image_url(url) {
        return write_error(
            "get_image_request",
            "invalid_image_url",
            "image host is outside the WEBTOON public image domains",
        );
    }
    let out = payload_buf();
    let mut c = 0;
    if !write_bytes(out, &mut c, br#"{"imageRequest":{"url":""#)
        || !append_json_unescaped_then_escaped(out, &mut c, url)
        || !write_bytes(out, &mut c, br#"","headers":{"Referer":""#)
        || !append_json_escaped(out, &mut c, &referer[..referer_len])
        || !write_bytes(out, &mut c, br#""}}}"#)
    {
        return write_error(
            "get_image_request",
            "internal_error",
            "response buffer overflow",
        );
    }
    write_success_payload("get_image_request", c)
}

// The reference uses the device's local calendar day for the latest feed.
// Clock RPC returns local gts; old hosts keep the existing popular-only list.
fn clock_supported(r: &[u8]) -> bool {
    json_object_member(r,b"hostFeatures").map(|v| { let v=trim_ascii(v); v.starts_with(b"[") && v.ends_with(b"]") && v[1..v.len()-1].split(|c|*c==b',').any(|x|trim_ascii(x)==br#""source_private_session_v1""#) }).unwrap_or(false)
}
fn local_weekday() -> Result<&'static [u8], &'static str> {
    let request=br#"{"type":"private_session","version":1,"op":"clock"}"#;
    let mut response=[0u8;1024];
    let n=host::http_request(request,&mut response).map_err(|_|"local clock unavailable")?;
    if n >= response.len() || json_object_member(&response[..n],b"ok") != Some(b"true".as_slice()) { return Err("local clock unavailable"); }
    let g=extract_json_string(&response[..n],b"gts").ok_or("invalid local clock")?;
    if g.len()!=19 || g[4]!=b'-' || g[7]!=b'-' || g[10]!=b'+' || g[13]!=b':' || g[16]!=b':' { return Err("invalid local clock"); }
    let year=strict_usize(&g[..4]).ok_or("invalid local clock")?;
    let month=strict_usize(&g[5..7]).ok_or("invalid local clock")?;
    let day=strict_usize(&g[8..10]).ok_or("invalid local clock")?;
    if year==0 || month==0 || month>12 { return Err("invalid local clock"); }
    let leap=year%4==0 && (year%100!=0 || year%400==0);
    let days=[31,if leap {29}else{28},31,30,31,30,31,31,30,31,30,31];
    if day==0 || day>days[month-1] { return Err("invalid local clock"); }
    let y=year-if month<3 {1}else{0};
    let offset=[0,3,2,5,0,3,5,1,4,6,2,4];
    let weekday=(y+y/4-y/100+y/400+offset[month-1]+day)%7;
    Ok([b"sunday".as_slice(),b"monday",b"tuesday",b"wednesday",b"thursday",b"friday",b"saturday"][weekday])
}
fn run_get_listings(req: &[u8]) -> u32 {
    let value = if clock_supported(req) {
        br#"{"listings":[{"id":"popular","name":"Popular","supportsPaging":true,"supportsFilters":false},{"id":"latest","name":"Latest","supportsPaging":false,"supportsFilters":false}]}"#.as_slice()
    } else {
        br#"{"listings":[{"id":"popular","name":"Popular","supportsPaging":true,"supportsFilters":false}]}"#.as_slice()
    };
    payload_buf()[..value.len()].copy_from_slice(value);
    write_success_payload("get_listings",value.len())
}
fn run_get_manga_list(req: &[u8]) -> u32 {
    let raw_cursor=json_object_member(req,b"args").and_then(|a|json_object_member(a,b"page")).and_then(|p|json_object_member(p,b"cursor"));
    let page=match raw_cursor {
        None | Some(b"null") => 1,
        Some(v) if v.len()>=2 && v[0]==b'"' && v[v.len()-1]==b'"' => match strict_usize(&v[1..v.len()-1]) { Some(n) if n>0=>n,_=>return write_error("get_manga_list","invalid_cursor","invalid listing cursor") },
        _=>return write_error("get_manga_list","invalid_cursor","invalid listing cursor"),
    };
    let listing=extract_json_string(req,b"listingId").unwrap_or(b"");
    let mut url=[0u8;2048];let mut u=0;
    if !append_slice(&mut url,&mut u,BASE) { return write_error("get_manga_list","internal_error","URL overflow"); }
    let next=match listing {
        b"popular"=>{
            let ranking=match page {1=>b"trending".as_slice(),2=>b"popular",3=>b"originals",4=>b"canvas",_=>return write_error("get_manga_list","invalid_cursor","invalid ranking page")};
            if !append_slice(&mut url,&mut u,b"/en/ranking/") || !append_slice(&mut url,&mut u,ranking) { return write_error("get_manga_list","internal_error","URL overflow"); }
            page<4
        },
        b"latest"=>{
            if !clock_supported(req) || page!=1 { return write_error("get_manga_list","invalid_cursor","invalid latest page"); }
            let day=match local_weekday(){Ok(v)=>v,Err(e)=>return write_error("get_manga_list","source_error",e)};
            if !append_slice(&mut url,&mut u,b"/en/originals/") || !append_slice(&mut url,&mut u,day) || !append_slice(&mut url,&mut u,b"?sortOrder=UPDATE") { return write_error("get_manga_list","internal_error","URL overflow"); }
            false
        },
        _=>return write_error("get_manga_list","invalid_request","unknown listing"),
    };
    let len=match request(&url[..u],SEARCH_REFERER) { Ok(v)=>v,Err(e)=>return write_error("get_manga_list",koma_source_sdk::fetch_error_code(e).0,"unable to fetch WEBTOON listing") };
    let doc=match host::html_parse(&body_buf()[..len]) { Ok(v)=>v,Err(_)=>return write_error("get_manga_list","parse_error","invalid listing HTML") };
    let selected=html_select_all(doc.raw(),b".webtoon_list li a",unsafe{&mut *core::ptr::addr_of_mut!(SELECT_BUFFER)});
    if selected <= 0 || selected as usize > 1024 { let _=host::html_close(doc);return write_error("get_manga_list","parse_error","invalid listing cards"); }
    let descriptors=unsafe{&*core::ptr::addr_of!(SELECT_BUFFER)};let out=payload_buf();let mut c=0;
    if !write_bytes(out,&mut c,br#"{"items":["#) { close_html_descriptors(descriptors,0,selected as usize);let _=host::html_close(doc);return write_error("get_manga_list","internal_error","output overflow"); }
    for i in 0..selected as usize {
        let x=i*4;let raw=i32::from_le_bytes([descriptors[x],descriptors[x+1],descriptors[x+2],descriptors[x+3]]);
        let ok=raw>0 && (i==0 || write_bytes(out,&mut c,b",")) && write_search_item(out,&mut c,host::HtmlDescriptor::from_raw(raw),req);
        if raw>0 { let _=host::html_close(host::HtmlDescriptor::from_raw(raw)); }
        if !ok { close_html_descriptors(descriptors,i+1,selected as usize);let _=host::html_close(doc);return write_error("get_manga_list","parse_error","invalid listing card"); }
    }
    let _=host::html_close(doc);
    if !write_bytes(out,&mut c,br#"],"page":{"hasMore":"#) || !write_bytes(out,&mut c,if next {b"true"} else {b"false"}) || !write_bytes(out,&mut c,br#", "nextCursor":"#) { return write_error("get_manga_list","internal_error","output overflow"); }
    if next {
        if !write_bytes(out,&mut c,b"\"") || !write_usize(out,&mut c,page+1) || !write_bytes(out,&mut c,b"\"") { return write_error("get_manga_list","internal_error","output overflow"); }
    } else if !write_bytes(out,&mut c,b"null") { return write_error("get_manga_list","internal_error","output overflow"); }
    if !write_bytes(out,&mut c,b"}}") { return write_error("get_manga_list","internal_error","output overflow"); }
    write_success_payload("get_manga_list",c)
}
fn run_get_home(_req: &[u8]) -> u32 {
    write_error("get_home", "not_implemented", "home feed is not supported")
}
fn run_get_filters(req: &[u8]) -> u32 {
    let data = if category_filters_supported(req) {
        br#"{"useSearchForFilters":false,"filters":[{"id":"searchType","name":"Search Type","type":"select","scope":"search","default":"all","options":[{"value":"all","label":"ALL"},{"value":"originals","label":"Originals"},{"value":"canvas","label":"Canvas"}]}]}"#.as_slice()
    } else {
        br#"{"useSearchForFilters":false,"filters":[]}"#.as_slice()
    };
    payload_buf()[..data.len()].copy_from_slice(data);
    write_success_payload("get_filters", data.len())
}
fn run_get_settings(req: &[u8]) -> u32 {
    let out=payload_buf();let mut n=0;
    if !write_bytes(out,&mut n,br#"{"settings":["#) { return write_error("get_settings","internal_error","overflow"); }
    if supports_text_pages(req) {
        let note=br#"{"id":"showAuthorsNotes","name":"Show author's notes","kind":"toggle","description":"Enable to see the author's notes at the end of chapters (if they're there).","default":"false"},"#;
        if !write_bytes(out,&mut n,note) { return write_error("get_settings","internal_error","overflow"); }
    }
    let rest=br#"{"id":"useMaxQuality","name":"Use maximum quality images","kind":"toggle","description":"Enable to load images in maximum quality.","default":"false"},{"id":"useSequentialNumbering","name":"Use sequential chapter numbering","kind":"toggle","description":"Enable to use sequential numbering instead of official episode numbers.","default":"false"}]}"#;
    if !write_bytes(out,&mut n,rest) { return write_error("get_settings","internal_error","overflow"); }
    write_success_payload("get_settings",n)
}

koma_source_sdk::koma_source_exports!("webtoons");

mod comments;
koma_source_sdk::koma_source_comments_export!(run_get_comments);

fn run_get_comments(request: &[u8]) -> u32 {
    let query = koma_source_sdk::comments::request(request);
    let chapter = query.as_ref().map_err(|code| *code).and_then(|query| {
        let manga = manga_id_parts(query.manga_id).ok_or("invalid_request")?;
        let (title, episode, route) = chapter_id_parts(query.chapter_id.ok_or("invalid_request")?)
            .ok_or("invalid_request")?;
        if manga != (title, route) { return Err("invalid_request"); }
        Ok(comments::Chapter { title, episode, canvas: route.starts_with(b"canvas/"), traditional_chinese: false })
    });
    comments::run(chapter, query.ok().and_then(|query| query.cursor))
}
