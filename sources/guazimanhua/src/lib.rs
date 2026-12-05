//! Guazimanhua public HTML source. See NOTICE for the upstream parser reference.
#![no_std]
use koma_source_sdk::chapters::{
    Chapter, ChapterNumber, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters,
};
use koma_source_sdk::host::{
    html_attr, html_close, html_parse, html_select, html_text, http_request, HtmlDescriptor,
};
use koma_source_sdk::json_utils::{
    append_json_escaped, extract_json_number, extract_json_string, json_object_member, request_page_number,
    write_bytes, write_url_encoded, write_usize,
};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use koma_source_sdk::{build_get_request, fetch_error_code, FetchError};
const BASE: &[u8] = b"https://www.guazimanhua.com";
const UA: &[u8] = b"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.guazimanhua.koma",
    name: "瓜子漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "主打中国大陆奇幻、修炼与系统逆袭长篇的中文漫画网（如《一人之下》《斗罗大陆4终极斗罗》《我是大神仙》），并收日韩漫画中文译本。",
    content_rating: "safe",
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
    settings: false,
    credentials: false,
    image_request: true,
};
koma_source_sdk::koma_source_buffers! { payload: 1024*1024, http_out: 2*1024*1024, body: 2*1024*1024, http_req: 8192, scratch: 16384, }
koma_source_sdk::koma_source_helpers!();
#[link(wasm_import_module = "koma_host")]
extern "C" {
    #[link_name = "html_select_all"]
    fn select_all(d: i32, s: *const u8, n: u32, o: *mut u8, c: u32) -> i32;
}
struct Doc(HtmlDescriptor);
impl Drop for Doc {
    fn drop(&mut self) {
        let _ = html_close(self.0);
    }
}
// One bounded handle buffer is owned by one live Selection at a time.
// Avoid a 32 KiB local/return array under the production interpreter stack.
static mut HANDLES: [i32; 8192] = [-1; 8192];
static mut HANDLES_BORROWED: bool = false;
struct Selection {
    len: usize,
}
impl Selection {
    fn new(d: HtmlDescriptor, s: &[u8]) -> Result<Self, &'static str> {
        unsafe {
            if HANDLES_BORROWED {
                return Err("nested HTML handle selection");
            }
            HANDLES_BORROWED = true;
        }
        let mut out = Self { len: 0 };
        let n = unsafe {
            select_all(
                d.raw(),
                s.as_ptr(),
                s.len() as u32,
                core::ptr::addr_of_mut!(HANDLES) as *mut u8,
                (8192 * 4) as u32,
            )
        };
        if n < 0 {
            return Err("html selection failed or exceeded capacity");
        }
        out.len = (n as usize).min(8192);
        if n as usize >= 8192 {
            return Err("html selection exceeded capacity");
        }
        Ok(out)
    }
    fn at(&self, i: usize) -> HtmlDescriptor {
        unsafe { core::mem::transmute(HANDLES[i]) }
    }
}
impl Drop for Selection {
    fn drop(&mut self) {
        for i in 0..self.len {
            unsafe {
                if HANDLES[i] >= 0 {
                    let _ = html_close(self.at(i));
                }
                HANDLES[i] = -1;
            }
        }
        unsafe {
            HANDLES_BORROWED = false;
        }
    }
}
fn child_text<'a>(d: HtmlDescriptor, s: &[u8], o: &'a mut [u8]) -> Option<&'a [u8]> {
    let e = Doc(html_select(d, s).ok()?);
    let n = html_text(e.0, o).ok()?;
    Some(trim_ascii(&o[..n]))
}
fn child_attr<'a>(d: HtmlDescriptor, s: &[u8], a: &[u8], o: &'a mut [u8]) -> Option<&'a [u8]> {
    let e = Doc(html_select(d, s).ok()?);
    let n = html_attr(e.0, a, o).ok()?;
    Some(&o[..n])
}
fn fetch(url: &[u8]) -> Result<Doc, FetchError> {
    let n = build_get_request(http_req_buf(), url, Some(BASE), &[(b"User-Agent", UA)])
        .ok_or(FetchError::Network)?;
    let n = http_request(&http_req_buf()[..n], http_out()).map_err(|_| FetchError::Network)?;
    // HTTP transport success does not mean a successful site response.
    let response = &http_out()[..n];
    if let Some(code) = extract_json_number(response, b"statusCode")
        .or_else(|| extract_json_number(response, b"status"))
    {
        let status = code.iter().fold(0u32, |n, b| {
            n.saturating_mul(10).saturating_add((b - b'0') as u32)
        });
        match status {
            200..=299 => {}
            404 => return Err(FetchError::NotFound),
            429 => return Err(FetchError::RateLimit),
            400..=499 => return Err(FetchError::ClientError),
            500..=599 => return Err(FetchError::ServerError),
            _ => return Err(FetchError::Network),
        }
    }
    let n = decode_json_body(response)?;
    html_parse(&body_buf()[..n])
        .map(Doc)
        .map_err(|_| FetchError::ClientError)
}
// Decode JSON string contents before URL encoding (including UTF-16 pairs).
fn decode_string<'a>(b: &[u8], out: &'a mut [u8]) -> Option<&'a [u8]> {
    let mut i = 0;
    let mut n = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            if !write_bytes(out, &mut n, &b[i..i + 1]) {
                return None;
            }
            i += 1;
            continue;
        }
        i += 1;
        let c = *b.get(i)?;
        i += 1;
        match c {
            b'"' | b'\\' | b'/' => {
                if !write_bytes(out, &mut n, &[c]) {
                    return None;
                }
            }
            b'n' | b'r' | b't' | b'b' | b'f' => {
                let c = match c {
                    b'n' => 10,
                    b'r' => 13,
                    b't' => 9,
                    b'b' => 8,
                    _ => 12,
                };
                if !write_bytes(out, &mut n, &[c]) {
                    return None;
                }
            }
            b'u' => {
                let mut cp = hex4(b.get(i..i + 4)?)?;
                i += 4;
                if (0xd800..=0xdbff).contains(&cp) {
                    if b.get(i..i + 2)? != b"\\u" {
                        return None;
                    }
                    i += 2;
                    let lo = hex4(b.get(i..i + 4)?)?;
                    i += 4;
                    if !(0xdc00..=0xdfff).contains(&lo) {
                        return None;
                    }
                    cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00)
                } else if (0xdc00..=0xdfff).contains(&cp) {
                    return None;
                }
                let mut tmp = [0u8; 4];
                let len = koma_source_sdk::json_utils::encode_utf8(cp, &mut tmp);
                if !write_bytes(out, &mut n, &tmp[..len]) {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some(&out[..n])
}
fn hex4(b: &[u8]) -> Option<u32> {
    let mut n = 0;
    for &c in b {
        let v = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => return None,
        };
        n = (n << 4) | v as u32
    }
    Some(n)
}
fn decimal(b: &[u8]) -> bool {
    !b.is_empty() && b.len() <= 12 && b.iter().all(u8::is_ascii_digit)
}
fn numeric_id<'a>(b: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    let id = b.strip_prefix(prefix)?;
    if decimal(id) {
        Some(id)
    } else {
        None
    }
}
fn path_id<'a>(b: &'a [u8], path: &[u8]) -> Option<&'a [u8]> {
    let b = b.strip_prefix(BASE).unwrap_or(b);
    numeric_id(b, path)
}
fn chapter_parts(b: &[u8]) -> Option<(&[u8], &[u8])> {
    let b = b.strip_prefix(b"guazi:chapter:")?;
    let p = b.iter().position(|&x| x == b':')?;
    let (m, c) = (&b[..p], &b[p + 1..]);
    if decimal(m) && decimal(c) {
        Some((m, c))
    } else {
        None
    }
}
fn allowed_image(u: &[u8]) -> bool {
    (u.starts_with(b"https://img.guazicdn.com/") || u.starts_with(b"https://mhfm5tel.cdndm5.com/"))
        && !u.iter().any(|&b| b <= 32 || b == 127 || b == b'\\')
}
fn site_url(path: &[u8], id: &[u8], out: &mut [u8]) -> usize {
    let mut n = 0;
    if write_bytes(out, &mut n, BASE)
        && write_bytes(out, &mut n, path)
        && write_bytes(out, &mut n, id)
    {
        n
    } else {
        0
    }
}
fn quoted(out: &mut [u8], n: &mut usize, b: &[u8]) -> bool {
    write_bytes(out, n, b"\"") && append_json_escaped(out, n, b) && write_bytes(out, n, b"\"")
}
// These Guazi display fields can contain numeric character references even
// after the DOM has decoded the page's outer escaping. Decode one more pass
// only for these fields, leaving the text used for chapter ordinals untouched.
fn quoted_guazi_display_text(out: &mut [u8], n: &mut usize, text: &[u8]) -> bool {
    if !text.windows(2).any(|pair| pair == b"&#") {
        return quoted(out, n, text);
    }
    let raw = scratch_a();
    let mut raw_len = 0;
    let start = *n;
    if append_json_escaped(raw, &mut raw_len, text)
        && write_bytes(out, n, b"\"")
        && koma_source_sdk::plain_text::append_entity_decoded_json_content(out, n, &raw[..raw_len])
        && write_bytes(out, n, b"\"")
    {
        return true;
    }
    // Unusual inputs or a failed second parse must not remove the original text.
    *n = start;
    quoted(out, n, text)
}
fn page_tail(out: &mut [u8], n: &mut usize, more: bool, page: usize) -> bool {
    if !write_bytes(out, n, br#"],"page":{"nextCursor":"#) {
        return false;
    }
    if more {
        write_bytes(out, n, b"\"")
            && write_usize(out, n, page + 1)
            && write_bytes(out, n, br#"","hasMore":true}}"#)
    } else {
        write_bytes(out, n, b"null,\"hasMore\":false}}")
    }
}
fn filter_value<'a>(filters: &'a [u8], key: &[u8], allowed: &[&[u8]]) -> Result<Option<&'a [u8]>, &'static str> {
    match json_object_member(filters, key) {
        None | Some(b"null") => Ok(None),
        Some(v) if v.len() >= 2 && v[0] == b'"' && v[v.len()-1] == b'"' => {
            let value = &v[1..v.len()-1];
            if allowed.contains(&value) { Ok(Some(value)) } else { Err("invalid filter") }
        },
        _ => Err("invalid filter"),
    }
}

fn next_matches(href: &[u8], query: &[u8], sort: &[u8], filters: &[Option<&[u8]>; 4], page: usize) -> bool {
    let h = href.strip_prefix(BASE).unwrap_or(href);
    let p = match h.strip_prefix(b"/category.php?") { Some(v) => v, None => return false };
    let mut seen = 0u8;
    for pair in p.split(|c| *c == b'&') {
        let Some(at) = pair.iter().position(|c| *c == b'=') else { return false };
        let mut value = [0u8; 4096]; let mut i = at+1; let mut n = 0;
        while i < pair.len() {
            let c = match pair[i] {
                b'%' => { if i+2 >= pair.len() { return false; } let hex = |c: u8| -> Option<u8> { match c { b'0'..=b'9'=>Some(c-b'0'),b'a'..=b'f'=>Some(c-b'a'+10),b'A'..=b'F'=>Some(c-b'A'+10),_=>None } }; let Some(v) = hex(pair[i+1]).zip(hex(pair[i+2])).map(|(a,b)|a*16+b) else { return false }; i+=3; v },
                b'+' => { i+=1; b' ' },
                c => { i+=1; c },
            };
            if n == value.len() { return false; } value[n] = c; n+=1;
        }
        let v = &value[..n];
        let flag = match &pair[..at] {
            b"keyword" if !query.is_empty() && v == query => 1,
            b"sort" if v == sort => 2,
            b"page" if core::str::from_utf8(v).ok().and_then(|s|s.parse::<usize>().ok()) == Some(page) => 4,
            b"cid" if filters[0] == Some(v) => 8,
            b"city" if filters[1] == Some(v) => 16,
            b"audience" if filters[2] == Some(v) => 32,
            b"is_end" if filters[3] == Some(v) => 64,
            _ => return false,
        };
        if seen & flag != 0 { return false; } seen |= flag;
    }
    let mut expected = 2 | 4 | if query.is_empty() { 0 } else { 1 };
    for (i,v) in filters.iter().enumerate() { if v.is_some() { expected |= 8 << i; } }
    seen == expected
}

fn run_list(req: &[u8], op: &str) -> u32 {
    let page = request_page_number(req);
    let raw = if op == "search" {
        extract_json_string(req, b"query").unwrap_or(b"")
    } else {
        b""
    };
    let mut query = [0u8; 4096];
    let q = match decode_string(raw, &mut query) {
        Some(x) => x,
        None => return write_error(op, "invalid_request", "invalid or overlong query"),
    };
    let listing = extract_json_string(req, b"listingId").unwrap_or(b"popular");
    if op != "search" && listing != b"popular" && listing != b"latest" {
        return write_error(op, "invalid_request", "unknown listing");
    }
    let mut url = [0u8; 8192];
    let mut n = 0;
    let a = json_object_member(req, b"args").unwrap_or(req);
    let filters = match json_object_member(a, b"filters") { None | Some(b"null") => b"{}".as_slice(), Some(v) if v.first() == Some(&b'{') => v, _ => return write_error(op,"invalid_request","invalid filters") };
    let allowed: &[(&[u8], &[&[u8]])] = &[
        (b"cid", &[b"0",b"41",b"9",b"29",b"5",b"42",b"8",b"23",b"25",b"31",b"22",b"21",b"54",b"11",b"30",b"15",b"13",b"14",b"148",b"97",b"55",b"61",b"17",b"27"]),
        (b"city", &[b"0",b"42",b"43",b"77",b"78",b"338"]),
        (b"audience", &[b"0",b"1",b"2"]), (b"is_end", &[b"0",b"2",b"1"]),
    ];
    let mut values: [Option<&[u8]>; 4] = [None; 4];
    for (i,(key, choices)) in allowed.iter().enumerate() {
        match filter_value(filters, key, choices) { Ok(Some(v)) if v != b"0" => values[i]=Some(v), Ok(_) => (), Err(_) => return write_error(op,"invalid_request","invalid filter") }
    }
    let default_sort = if listing == b"latest" {
        b"update" as &[u8]
    } else {
        b"hits"
    };
    let selected_sort = match filter_value(filters, b"sort", &[b"daily",b"hits",b"update",b"score"]) { Ok(v)=>v, Err(_)=>return write_error(op,"invalid_request","invalid filter") };
    let sort = selected_sort.unwrap_or(default_sort);
    if !(write_bytes(&mut url, &mut n, BASE)
        && write_bytes(&mut url, &mut n, b"/category.php?sort=")
        && write_bytes(&mut url, &mut n, sort)
        && write_bytes(&mut url, &mut n, b"&page=")
        && write_usize(&mut url, &mut n, page)
        && write_bytes(&mut url, &mut n, b"&keyword=")
        && write_url_encoded(&mut url, &mut n, q))
    {
        return write_error(op, "invalid_request", "query too long");
    }
    for (i,(key,_)) in allowed.iter().enumerate() {
        if let Some(v) = values[i] {
            if !(write_bytes(&mut url,&mut n,b"&") && write_bytes(&mut url,&mut n,key) && write_bytes(&mut url,&mut n,b"=") && write_bytes(&mut url,&mut n,v)) { return write_error(op,"invalid_request","query too long"); }
        }
    }
    let d = match fetch(&url[..n]) {
        Ok(d) => d,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error(op, c, m);
        }
    };
    let cards = match Selection::new(d.0, b"article.card") {
        Ok(x) => x,
        Err(m) => return write_error(op, "parse_error", m),
    };
    let out = payload_buf();
    let mut n = 0;
    let mut count = 0;
    if !write_bytes(out, &mut n, b"{\"items\":[") {
        return write_error(op, "internal_error", "overflow");
    }
    for i in 0..cards.len {
        let mut href = [0u8; 512];
        let mut title = [0u8; 4096];
        let mut cover = [0u8; 4096];
        let h = match child_attr(cards.at(i), b"a.cover-wrap", b"href", &mut href) {
            Some(x) => x,
            None => return write_error(op, "parse_error", "missing comic link"),
        };
        let id = match path_id(h, b"/comic.php?id=") {
            Some(x) => x,
            None => return write_error(op, "parse_error", "invalid comic link"),
        };
        let t = match child_text(cards.at(i), b"h3 a", &mut title) {
            Some(x) if !x.is_empty() => x,
            _ => return write_error(op, "parse_error", "missing title"),
        };
        let u = match child_attr(cards.at(i), b"img.cover", b"src", &mut cover) {
            Some(x) if allowed_image(x) => x,
            _ => return write_error(op, "parse_error", "unsupported cover URL"),
        };
        if count > 0 && !write_bytes(out, &mut n, b",") {
            return write_error(op, "internal_error", "overflow");
        }
        let ok = write_bytes(out, &mut n, br#"{"id":"guazi:manga:"#)
            && write_bytes(out, &mut n, id)
            && write_bytes(out, &mut n, br#"","title":"#)
            && quoted(out, &mut n, t)
            && write_bytes(out, &mut n, br#", "cover":{"kind":"url","url":"#)
            && quoted(out, &mut n, u)
            && write_bytes(
                out,
                &mut n,
                br#"},"authors":[],"status":"unknown","contentRating":"safe""#,
            );
        if !ok {
            return write_error(op, "internal_error", "overflow");
        }
        // Keep the provider's card text together: its segments are not reliably
        // typed as author or genre. No extra request or legacy field changes.
        if koma_source_sdk::source_protocol::feature(req, koma_source_sdk::list_info::HOST_FEATURE) {
            let mut meta = [0u8; 513];
            if let Ok(node) = html_select(cards.at(i), b"div.meta") {
                let node = Doc(node);
                if let Ok(len) = html_text(node.0, &mut meta) {
                    if len < meta.len() {
                        let text = trim_ascii(&meta[..len]);
                        if !text.is_empty() {
                            let _ = koma_source_sdk::list_info::append(out, &mut n, req, &[
                                koma_source_sdk::list_info::ListInfo::Text { text, label: None },
                            ]);
                        }
                    }
                }
            }
        }
        if !write_bytes(out, &mut n, b"}") {
            return write_error(op, "internal_error", "overflow");
        }
        count += 1;
    }
    drop(cards);
    let pager = match Selection::new(d.0, b"nav.pager a") {
        Ok(x) => x,
        Err(m) => return write_error(op, "parse_error", m),
    };
    let mut more = false;
    for i in 0..pager.len {
        let mut b = [0u8; 128];
        if let Ok(n) = html_text(pager.at(i), &mut b) {
            if trim_ascii(&b[..n]) == b">" {
                if selected_sort.is_some() || values.iter().any(Option::is_some) {
                    let mut h = [0u8; 8192];
                    let len = match html_attr(pager.at(i), b"href", &mut h) { Ok(len) if len < h.len() => len, _ => return write_error(op,"parse_error","invalid next link") };
                    if !next_matches(&h[..len], q, sort, &values, page.saturating_add(1)) { return write_error(op,"parse_error","filter pagination mismatch"); }
                }
                more = true
            }
        }
    }
    if !page_tail(out, &mut n, more, page) {
        return write_error(op, "internal_error", "overflow");
    }
    write_success_payload(op, n)
}
fn run_search(r: &[u8]) -> u32 {
    run_list(r, "search")
}
fn run_get_manga_list(r: &[u8]) -> u32 {
    run_list(r, "get_manga_list")
}
fn run_get_manga(req: &[u8]) -> u32 {
    let id = match extract_json_string(req, b"mangaId").and_then(|b| numeric_id(b, b"guazi:manga:"))
    {
        Some(x) => x,
        None => return write_error("get_manga", "invalid_request", "invalid manga ID"),
    };
    let mut url = [0u8; 512];
    let ulen = site_url(b"/comic.php?id=", id, &mut url);
    let d = match fetch(&url[..ulen]) {
        Ok(x) => x,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error("get_manga", c, m);
        }
    };
    let mut title = [0u8; 4096];
    let mut cover = [0u8; 4096];
    let mut desc = [0u8; 16384];
    let mut author = [0u8; 4096];
    let mut meta = [0u8; 512];
    let t = match child_text(d.0, b"div.mobile-comic-title", &mut title) {
        Some(x) if !x.is_empty() => x,
        _ => return write_error("get_manga", "parse_error", "missing title"),
    };
    let u = match child_attr(d.0, b"img.mobile-comic-cover", b"src", &mut cover) {
        Some(x) if allowed_image(x) => x,
        _ => return write_error("get_manga", "parse_error", "unsupported cover URL"),
    };
    let de = child_text(d.0, b"p.mobile-comic-desc", &mut desc).unwrap_or(b"");
    let a = child_text(d.0, b"div.cinema-strip > div:first-child b", &mut author).unwrap_or(b"");
    let me = child_text(d.0, b"p.mobile-comic-meta", &mut meta).unwrap_or(b"");
    let status = if koma_source_sdk::json_utils::contains_bytes(me, "完结".as_bytes()) {
        b"completed" as &[u8]
    } else if koma_source_sdk::json_utils::contains_bytes(me, "连载".as_bytes()) {
        b"ongoing"
    } else {
        b"unknown"
    };
    let out = payload_buf();
    let mut n = 0;
    let ok = write_bytes(out, &mut n, br#"{"manga":{"id":"guazi:manga:"#)
        && write_bytes(out, &mut n, id)
        && write_bytes(out, &mut n, br#"","title":"#)
        && quoted(out, &mut n, t)
        && write_bytes(out, &mut n, br#", "cover":{"kind":"url","url":"#)
        && quoted(out, &mut n, u)
        && write_bytes(out, &mut n, br#"},"description":"#)
        && quoted(out, &mut n, de)
        && write_bytes(out, &mut n, br#", "authors":["#)
        && quoted_guazi_display_text(out, &mut n, a)
        && write_bytes(out, &mut n, br#"],"status":"#)
        && quoted(out, &mut n, status)
        && write_bytes(
            out,
            &mut n,
            br#", "contentRating":"safe","tags":[],"links":[{"kind":"source","url":"#,
        )
        && quoted(out, &mut n, &url[..ulen])
        && write_bytes(out, &mut n, b"}]}}");
    if !ok {
        return write_error("get_manga", "internal_error", "overflow");
    }
    write_success_payload("get_manga", n)
}
// Display numbers only. The catalog's positions follow the site's reader links.
fn chapter_ordinal(title: &[u8]) -> Option<usize> {
    let title = trim_ascii(title);
    let title = title.strip_prefix("第".as_bytes()).unwrap_or(title);
    let digits = title.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let remainder = &title[digits..];
    let label = if remainder.is_empty() || remainder[0].is_ascii_whitespace() {
        trim_ascii(remainder)
    } else if let Some(label) = remainder
        .strip_prefix("话".as_bytes())
        .or_else(|| remainder.strip_prefix("話".as_bytes()))
        .or_else(|| remainder.strip_prefix("章".as_bytes()))
    {
        trim_ascii(label)
    } else {
        return None;
    };
    // A numbered announcement is still a special entry, not a story chapter.
    for prefix in [
        "公告",
        "停更",
        "致歉声明",
        "封面",
        "人物档案",
        "预告",
        "前情回顾",
    ] {
        if label.starts_with(prefix.as_bytes()) {
            return None;
        }
    }
    Some(
        title[..digits]
            .iter()
            .fold(0usize, |n, b| n * 10 + (b - b'0') as usize),
    )
}
// Only the site's own matching detail page, an empty directory container and
// its unambiguous zero-count update card establish that no chapters exist.
// Missing or contradictory structure remains a parse error.
fn confirmed_no_chapters(doc: HtmlDescriptor, id: &[u8]) -> bool {
    let config = match Selection::new(doc, b"script#guazi-local-reading-config") {
        Ok(x) if x.len == 1 => x,
        _ => return false,
    };
    let mut text = [0u8; 2048];
    let n = match html_text(config.at(0), &mut text) { Ok(n) => n, Err(_) => return false };
    if extract_json_string(&text[..n], b"mode") != Some(b"detail".as_slice())
        || extract_json_number(&text[..n], b"comicId") != Some(id) { return false; }
    drop(config);
    for (selector, expected) in [
        (b"section#chapters div[data-chapter-list]".as_slice(), 1),
        (b"section#chapters div[data-chapter-list] > *".as_slice(), 0),
        (b"section.mobile-comic-all-chapters".as_slice(), 0),
    ] {
        match Selection::new(doc, selector) {
            Ok(x) if x.len == expected => {},
            _ => return false,
        }
    }
    let cards = match Selection::new(doc, b"section.side-card") { Ok(x) => x, Err(_) => return false };
    let mut matches = 0;
    for i in 0..cards.len {
        let mut heading = [0u8; 128];
        if child_text(cards.at(i), b"h3", &mut heading) != Some("更新信息".as_bytes()) { continue; }
        matches += 1;
        let mut body = [0u8; 2048];
        let body = match child_text(cards.at(i), b"p.desc", &mut body) { Some(x) => x, None => return false };
        let prefix = "更新时间：".as_bytes();
        let marker = "最新章节：暂无章节章节总数：0 话状态：".as_bytes();
        if !body.starts_with(prefix) { return false; }
        let remainder = &body[prefix.len()..];
        let pos = match remainder.windows(marker.len()).position(|x| x == marker) { Some(x) if x > 0 => x, _ => return false };
        let status = &remainder[pos + marker.len()..];
        if status != "完结".as_bytes() && status != "连载".as_bytes() { return false; }
        if remainder[..pos].windows("章节".len()).any(|x| x == "章节".as_bytes()) { return false; }
    }
    matches == 1
}
fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, (&'static str, &'static str)> {
    let id = extract_json_string(req, b"mangaId")
        .and_then(|value| numeric_id(value, b"guazi:manga:"))
        .ok_or(("invalid_request", "invalid manga ID"))?;
    let mut url = [0u8; 512];
    let n = site_url(b"/comic.php?id=", id, &mut url);
    let doc = fetch(&url[..n]).map_err(fetch_error_code)?;
    let rows = Selection::new(
        doc.0,
        b"section.mobile-comic-all-chapters div.mobile-chapter-grid a",
    )
    .map_err(|message| ("parse_error", message))?;
    if rows.len == 0 {
        drop(rows);
        return Err(if confirmed_no_chapters(doc.0, id) {
            ("no_chapters", "site reports no chapters")
        } else {
            ("parse_error", "chapter directory missing")
        });
    }
    let sdk_error = |error: koma_source_sdk::source::SourceError| (error.code(), error.message());
    let mut catalog = GroupedChapters::new(payload_buf(), req).map_err(sdk_error)?;
    let mut manga = [0u8; 32];
    let mut manga_len = 0;
    if !write_bytes(&mut manga, &mut manga_len, b"guazi:manga:")
        || !write_bytes(&mut manga, &mut manga_len, id)
    {
        return Err(("internal_error", "manga ID overflow"));
    }
    let mut resume_after = extract_json_string(req, b"cursor");
    let mut last_id = [0u8; 12];
    let mut last_len = 0;
    let mut response_size_budget = PAYLOAD_CAP - 1024;
    for i in 0..rows.len {
        let mut href = [0u8; 512];
        let mut title = [0u8; 4096];
        let href_len = html_attr(rows.at(i), b"href", &mut href)
            .map_err(|_| ("parse_error", "missing chapter link"))?;
        let code = path_id(&href[..href_len], b"/chapter.php?id=")
            .ok_or(("parse_error", "invalid chapter link"))?;
        if let Some(cursor) = resume_after {
            if cursor == code {
                resume_after = None;
            }
            continue;
        }
        let title_len = html_text(rows.at(i), &mut title)
            .map_err(|_| ("parse_error", "missing chapter title"))?;
        let title = trim_ascii(&title[..title_len]);
        let mut chapter_id = [0u8; 48];
        let mut chapter_id_len = 0;
        if !write_bytes(&mut chapter_id, &mut chapter_id_len, b"guazi:chapter:")
            || !write_bytes(&mut chapter_id, &mut chapter_id_len, id)
            || !write_bytes(&mut chapter_id, &mut chapter_id_len, b":")
            || !write_bytes(&mut chapter_id, &mut chapter_id_len, code)
        {
            return Err(("internal_error", "chapter ID overflow"));
        }
        let mut decoded = [0u8; 4096];
        let display_title = chapter_display_text(title, &mut decoded);
        let mut chapter = Chapter::new(&chapter_id[..chapter_id_len], &manga[..manga_len], display_title);
        // Keep long catalogs under the runtime response limit. IDs are
        // bounded above, and JSON escaping can use at most six bytes per
        // input byte. Resume at the last sent site ID, even if newer links
        // were added before it in the meantime.
        let row_budget = 384 + display_title.len() * 6;
        if row_budget > response_size_budget && last_len > 0 {
            return catalog.finish(ChapterPage::NextCursor(&last_id[..last_len])).map_err(sdk_error);
        }
        response_size_budget -= row_budget;
        chapter.chapter_number = chapter_ordinal(title).map(ChapterNumber::Integer);
        chapter.language = Some(b"zh");
        // The DOM is newest first. The site's reader follows these same links
        // in the other direction, including entries without displayed numbers.
        catalog
            .push(chapter, ChapterPlacement::InGroup {
                group: b"source-catalog",
                position: (rows.len - i - 1) as u64,
            })
            .map_err(sdk_error)?;
        last_len = code.len();
        last_id[..last_len].copy_from_slice(code);
    }
    if resume_after.is_some() {
        return Err(("parse_error", "chapter cursor disappeared"));
    }
    catalog.finish(ChapterPage::Complete).map_err(sdk_error)
}

fn chapter_display_text<'a>(text: &'a [u8], decoded: &'a mut [u8]) -> &'a [u8] {
    if !text.windows(2).any(|pair| pair == b"&#") {
        return text;
    }
    let encoded = scratch_b();
    let mut length = 0;
    if quoted_guazi_display_text(encoded, &mut length, text) {
        if let Some(value) = decode_string(&encoded[1..length - 1], decoded) {
            return value;
        }
    }
    text
}

fn write_chapter_error((code, message): (&'static str, &'static str)) -> u32 {
    write_error("get_chapters", code, message)
}
fn run_get_pages(req: &[u8]) -> u32 {
    let (m, c) = match extract_json_string(req, b"chapterId").and_then(chapter_parts) {
        Some(x) => x,
        None => return write_error("get_pages", "invalid_request", "invalid chapter ID"),
    };
    let mut url = [0u8; 512];
    let n = site_url(b"/chapter.php?id=", c, &mut url);
    let d = match fetch(&url[..n]) {
        Ok(x) => x,
        Err(e) => {
            let (c, m) = fetch_error_code(e);
            return write_error("get_pages", c, m);
        }
    };
    // The site's new reader identifies its stream by data-reader-images.
    // Choose one container so a page with both layouts cannot duplicate pages.
    let selector: &[u8] = match html_select(d.0, b"section[data-reader-images]") {
        Ok(stream) => {
            let _stream = Doc(stream);
            b"section[data-reader-images] img.reading-image[data-page]"
        }
        Err(_) => b"section.reader-images img",
    };
    let imgs = match Selection::new(d.0, selector) {
        Ok(x) => x,
        Err(m) => return write_error("get_pages", "parse_error", m),
    };
    if imgs.len == 0 {
        return write_error(
            "get_pages",
            "source_error",
            "no publicly available page images",
        );
    }
    let out = payload_buf();
    let mut n = 0;
    if !write_bytes(out, &mut n, b"{\"pages\":[") {
        return write_error("get_pages", "internal_error", "overflow");
    }
    for i in 0..imgs.len {
        let mut buf = [0u8; 8192];
        let u = match html_attr(imgs.at(i), b"src", &mut buf) {
            Ok(n) if allowed_image(&buf[..n]) => &buf[..n],
            _ => return write_error("get_pages", "parse_error", "unsupported page URL"),
        };
        if i > 0 && !write_bytes(out, &mut n, b",") {
            return write_error("get_pages", "internal_error", "overflow");
        }
        let ok = write_bytes(out, &mut n, br#"{"id":"guazi:page:"#)
            && write_bytes(out, &mut n, m)
            && write_bytes(out, &mut n, b":")
            && write_bytes(out, &mut n, c)
            && write_bytes(out, &mut n, b":")
            && write_usize(out, &mut n, i)
            && write_bytes(out, &mut n, br#"","index":"#)
            && write_usize(out, &mut n, i)
            && write_bytes(out, &mut n, br#", "image":{"kind":"url","url":"#)
            && quoted(out, &mut n, u)
            && write_bytes(out, &mut n, b"}}");
        if !ok {
            return write_error("get_pages", "internal_error", "overflow");
        }
    }
    if !write_bytes(out, &mut n, b"]}") {
        return write_error("get_pages", "internal_error", "overflow");
    }
    write_success_payload("get_pages", n)
}
fn run_get_image_request(req: &[u8]) -> u32 {
    let url = match extract_json_string(req, b"url") {
        Some(x) if allowed_image(x) => x,
        _ => {
            return write_error(
                "get_image_request",
                "invalid_request",
                "unsupported image URL",
            )
        }
    };
    let mut referer = [0u8; 512];
    let mut r = 0;
    write_bytes(&mut referer, &mut r, BASE);
    write_bytes(&mut referer, &mut r, b"/");
    if let Some(p) = extract_json_string(req, b"pageId").filter(|p| {
        !p.is_empty()
            && !url.starts_with(b"https://img.guazicdn.com/th/comics/cover/")
            && !url.starts_with(b"https://mhfm5tel.cdndm5.com/")
    }) {
        let p = match p.strip_prefix(b"guazi:page:") {
            Some(x) => x,
            None => return write_error("get_image_request", "invalid_request", "invalid page ID"),
        };
        let mut it = p.split(|&b| b == b':');
        let m = it.next().unwrap_or(b"");
        let c = it.next().unwrap_or(b"");
        let i = it.next().unwrap_or(b"");
        if !decimal(m) || !decimal(c) || !decimal(i) || it.next().is_some() {
            return write_error("get_image_request", "invalid_request", "invalid page ID");
        }
        r = site_url(b"/chapter.php?id=", c, &mut referer);
    }
    let out = payload_buf();
    let mut n = 0;
    let ok = write_bytes(out, &mut n, br#"{"url":"#)
        && quoted(out, &mut n, url)
        && write_bytes(out, &mut n, br#", "headers":{"Referer":"#)
        && quoted(out, &mut n, &referer[..r])
        && write_bytes(out, &mut n, br#", "User-Agent":"#)
        && quoted(out, &mut n, UA)
        && write_bytes(out, &mut n, b"}}");
    if !ok {
        return write_error("get_image_request", "internal_error", "overflow");
    }
    write_success_payload("get_image_request", n)
}
fn run_get_listings(_r: &[u8]) -> u32 {
    let b="{\"listings\":[{\"id\":\"popular\",\"name\":\"热门漫画\",\"supportsFilters\":false},{\"id\":\"latest\",\"name\":\"最新更新\",\"supportsFilters\":false}]}".as_bytes();
    payload_buf()[..b.len()].copy_from_slice(b);
    write_success_payload("get_listings", b.len())
}
fn run_get_home(_r: &[u8]) -> u32 {
    write_error("get_home", "unimplemented", "not supported")
}
fn run_get_filters(_r: &[u8]) -> u32 {
    // Sort has distinct existing popular/latest defaults, so no common default is injected.
    let d = r#"{"useSearchForFilters":false,"filters":[{"id":"cid","scope":"search","name":"分类","type":"select","options":[{"value":"0","label":"全部"},{"value":"41","label":"耽美"},{"value":"9","label":"恋爱"},{"value":"29","label":"校园"},{"value":"5","label":"霸总"},{"value":"42","label":"都市"},{"value":"8","label":"穿越"},{"value":"23","label":"古风"},{"value":"25","label":"玄幻"},{"value":"31","label":"奇幻"},{"value":"22","label":"科幻"},{"value":"21","label":"灵异"},{"value":"54","label":"动作"},{"value":"11","label":"悬疑"},{"value":"30","label":"冒险"},{"value":"15","label":"搞笑"},{"value":"13","label":"热血"},{"value":"14","label":"恐怖"},{"value":"148","label":"系统"},{"value":"97","label":"逆袭"},{"value":"55","label":"脑洞"},{"value":"61","label":"复仇"},{"value":"17","label":"真人"},{"value":"27","label":"其它"}],"default":"0"},{"id":"city","scope":"search","name":"地区","type":"select","options":[{"value":"0","label":"全部"},{"value":"42","label":"大陆"},{"value":"43","label":"欧美"},{"value":"77","label":"港台"},{"value":"78","label":"日韩"},{"value":"338","label":"国漫"}],"default":"0"},{"id":"audience","scope":"search","name":"受众","type":"select","options":[{"value":"0","label":"全部"},{"value":"1","label":"男频"},{"value":"2","label":"女频"}],"default":"0"},{"id":"is_end","scope":"search","name":"进度","type":"select","options":[{"value":"0","label":"全部"},{"value":"2","label":"连载中"},{"value":"1","label":"已完结"}],"default":"0"},{"id":"sort","scope":"search","name":"排序","type":"select","options":[{"value":"daily","label":"今日热门"},{"value":"hits","label":"人气"},{"value":"update","label":"更新"},{"value":"score","label":"评分"}]}]}"#.as_bytes();
    payload_buf()[..d.len()].copy_from_slice(d);
    write_success_payload("get_filters", d.len())
}
fn run_get_settings(_r: &[u8]) -> u32 {
    write_error("get_settings", "unimplemented", "not supported")
}
koma_source_sdk::koma_source_exports!("guazimanhua", typed_chapters, write_chapter_error);
