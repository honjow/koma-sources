#![no_std]
// Workspace builds can enable miniz_oxide's alloc feature through another source.
// Keep the decoder's fixed buffers, and supply the same allocator as other no_std sources.
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
// Independent Rust port of Keiyoushi BiliManga, Apache-2.0,
// ref 16cde44564d45c3fa9c14371b4d9152606a9821d.
use koma_source_sdk::{
    host,
    http::{CallError, Client, Request, RequireSuccess, Response, RequestSpec, ResponseKind, Header},
    session::SessionRef,
    json_utils::*,
    source::{SourceCapabilities, SourceInfo},
};
use koma_source_sdk::source_protocol as protocol;
mod schema;
mod search_captcha;
const BASE: &[u8] = b"https://www.bilimanga.net";
// This is Mihon's default mobile browser profile. Its global UA can be customized
// by its user; the Koma source uses the verified default with matching client hints.
const UA: &[u8] = b"Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Mobile Safari/537.36";
const DOCUMENT_ACCEPT: &[u8] = b"text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7";
const IMAGE_ACCEPT: &[u8] = b"image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8";
const CHROME_BRANDS: &[u8] = br#""Google Chrome";v="149", "Chromium";v="149", "Not)A;Brand";v="24""#;
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "net.bilimanga.koma",
    name: "哔哩漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "側重日本漫畫中文漢化的站點（如《王者天下》《學生會也有洞！》），尤以輕小說改編與已動畫化作品為多，設週薦榜、週鮮花榜與新書榜並附章節評論。",
    content_rating: "suggestive",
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
    credentials: false,
};
koma_source_sdk::koma_source_buffers! {payload:1024*1024-1024,http_out:2*1024*1024,body:2*1024*1024,http_req:16384,scratch:8192,}
koma_source_sdk::koma_source_helpers!();
type R<T> = Result<T, &'static str>;
#[link(wasm_import_module = "koma_host")]
extern "C" {
    #[link_name = "html_select_all"]
    fn all(d: i32, s: *const u8, n: u32, o: *mut i32, c: u32) -> i32;
}
struct Node(host::HtmlDescriptor);
impl Drop for Node {
    fn drop(&mut self) {
        let _ = host::html_close(self.0);
    }
}
impl Node {
    fn parse(b: &[u8]) -> R<Self> {
        host::html_parse(b).map(Self).map_err(|_| "parse_error")
    }
    fn select(&self, s: &[u8]) -> R<Self> {
        host::html_select(self.0, s)
            .map(Self)
            .map_err(|_| "parse_error")
    }
    fn text<'a>(&self, b: &'a mut [u8]) -> R<&'a [u8]> {
        let n = host::html_text(self.0, b).map_err(|_| "capacity_exceeded")?;
        if n >= b.len() {
            return Err("capacity_exceeded");
        };
        Ok(trim_ascii(&b[..n]))
    }
    fn attr<'a>(&self, k: &[u8], b: &'a mut [u8]) -> R<&'a [u8]> {
        let n = host::html_attr(self.0, k, b).map_err(|_| "parse_error")?;
        if n >= b.len() {
            return Err("capacity_exceeded");
        };
        Ok(&b[..n])
    }
}
struct Nodes {
    ids: [i32; 8192],
    n: usize,
}
impl Nodes {
    fn get(d: &Node, s: &[u8]) -> R<Self> {
        let mut a = Self {
            ids: [0; 8192],
            n: 0,
        };
        let n = unsafe {
            all(
                d.0.raw(),
                s.as_ptr(),
                s.len() as u32,
                a.ids.as_mut_ptr(),
                (a.ids.len() * 4) as u32,
            )
        };
        if n < 0 || n as usize >= a.ids.len() {
            return Err("capacity_exceeded");
        };
        a.n = n as usize;
        Ok(a)
    }
    fn at(&self, i: usize) -> core::mem::ManuallyDrop<Node> {
        core::mem::ManuallyDrop::new(Node(host::HtmlDescriptor::from_raw(self.ids[i])))
    }
}
impl Drop for Nodes {
    fn drop(&mut self) {
        for id in &self.ids[..self.n] {
            let _ = host::html_close(host::HtmlDescriptor::from_raw(*id));
        }
    }
}
fn w(o: &mut [u8], n: &mut usize, v: &[u8]) -> R<()> {
    if write_bytes(o, n, v) {
        Ok(())
    } else {
        Err("capacity_exceeded")
    }
}
fn q(o: &mut [u8], n: &mut usize, v: &[u8]) -> R<()> {
    w(o, n, b"\"")?;
    if !append_json_escaped(o, n, v) {
        return Err("capacity_exceeded");
    };
    w(o, n, b"\"")
}
fn num(o: &mut [u8], n: &mut usize, v: usize) -> R<()> {
    if write_usize(o, n, v) {
        Ok(())
    } else {
        Err("capacity_exceeded")
    }
}
fn args(r: &[u8]) -> &[u8] {
    json_object_member(r, b"args").unwrap_or(r)
}
fn string<'a>(r: &'a [u8], k: &[u8]) -> R<&'a [u8]> {
    protocol::raw_string(r, k)?.ok_or("invalid_request")
}
fn positive(s: &[u8]) -> R<usize> {
    if s.is_empty() || s[0] == b'0' {
        return Err("invalid_request");
    };
    let mut n = 0usize;
    for c in s {
        if !c.is_ascii_digit() {
            return Err("invalid_request");
        };
        n = n
            .checked_mul(10)
            .and_then(|n| n.checked_add((c - b'0') as usize))
            .ok_or("invalid_request")?;
    }
    Ok(n)
}
fn mid(r: &[u8]) -> R<&[u8]> {
    let id = string(args(r), b"mangaId")?;
    let m = id.strip_prefix(b"bilimanga:").ok_or("invalid_request")?;
    positive(m)?;
    Ok(m)
}
fn path<'a>(prefix: &[u8], id: &[u8], suffix: &[u8], b: &'a mut [u8]) -> R<&'a [u8]> {
    let mut n = 0;
    w(b, &mut n, prefix)?;
    w(b, &mut n, id)?;
    w(b, &mut n, suffix)?;
    Ok(&b[..n])
}
fn manga_path<'a>(id: &[u8], b: &'a mut [u8]) -> R<&'a [u8]> {
    path(b"/detail/", id, b".html", b)
}
fn absolute<'a>(p: &[u8], b: &'a mut [u8]) -> R<&'a [u8]> {
    let mut n = 0;
    if p.starts_with(b"https://") {
        w(b, &mut n, p)?
    } else if p.starts_with(b"//") {
        w(b, &mut n, b"https:")?;
        w(b, &mut n, p)?
    } else if p.starts_with(b"/") {
        w(b, &mut n, BASE)?;
        w(b, &mut n, p)?
    } else {
        return Err("parse_error");
    };
    Ok(&b[..n])
}
enum DocumentRequest {
    Direct,
    Neighbor,
    Search {
        track_document_challenge: bool,
        include_response_url: bool,
    },
}
fn write_document_request(req: &mut [u8], n: &mut usize, p: &[u8], mode: DocumentRequest, method: &[u8]) -> R<()> {
    let mut u = [0; 8192];
    let u = if p.starts_with(BASE) && p.get(BASE.len()) == Some(&b'/') { p } else { path(BASE, p, b"", &mut u)? };
    w(req, n, br#"{"version":1,"method":"#)?;
    q(req, n, method)?;
    w(req, n, br#","url":"#)?;
    q(req, n, u)?;
    w(req, n, b",\"headers\":{\"User-Agent\":")?;
    q(req, n, UA)?;
    w(req, n, b",\"Referer\":\"https://www.bilimanga.net/\",\"Accept\":")?;
    q(req, n, DOCUMENT_ACCEPT)?;
    w(req, n, b",\"Sec-CH-UA\":")?;
    q(req, n, CHROME_BRANDS)?;
    w(
        req,
        n,
        br#","Accept-Language":"zh","Sec-CH-UA-Mobile":"?1","Sec-CH-UA-Platform":"\"Android\"","Sec-Fetch-Site":"same-origin","Sec-Fetch-Mode":"navigate","Sec-Fetch-User":"?1","Sec-Fetch-Dest":"document","Upgrade-Insecure-Requests":"1""#,
    )?;
    match mode {
        DocumentRequest::Direct | DocumentRequest::Search { .. } => w(req, n, b",\"Cookie\":\"night=1\"")?,
        // The adjacent reader probe does not add the source's night cookie.
        DocumentRequest::Neighbor => (),
    }
    w(req, n, b"}")?;
    if let DocumentRequest::Search { track_document_challenge, include_response_url } = mode {
        if track_document_challenge {
            w(req, n, br#","wantChallengeRequestId":"document""#)?;
        }
        if include_response_url {
            w(req, n, br#","responseMetadata":{"finalUrl":true}"#)?;
        }
    }
    w(req, n, b"}")
}
fn send_http(request: &[u8]) -> R<Response<'static>> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    Client::<CallError>::new(&[&RequireSuccess])
        .send(Request::from_json(request), http_out())
        .map_err(|error| match error {
            CallError::Rejected(code) => code,
            _ => "network_error",
        })
}
fn parse_document(body: &[u8]) -> R<Node> {
    let root = Node::parse(body)?;
    if root.select(b".aui-ver-form").is_ok() {
        return Err("challenge_required");
    }
    Ok(root)
}
fn fetch_document(p: &[u8], mode: DocumentRequest) -> R<(Response<'static>, usize)> {
    let req = http_req_buf();
    let mut n = 0;
    write_document_request(req, &mut n, p, mode, b"GET")?;
    let response = send_http(&req[..n])?;
    let size = response.decode_body_into(body_buf())?;
    Ok((response, size))
}
fn fetch(p: &[u8]) -> R<Node> {
    let (_, size) = fetch_document(p, DocumentRequest::Direct)?;
    parse_document(&body_buf()[..size])
}
fn require_request_policy(r: &[u8]) -> R<()> {
    if protocol::feature(r, b"source_rate_limit_bilimanga_v1")
        || protocol::feature(r, b"source_request_limits_v1") {
        Ok(())
    } else {
        Err("unsupported_source_rate_limit")
    }
}

fn result(op: &str, r: R<usize>) -> u32 {
    match r {
        Ok(n) => write_success_payload(op, n),
        Err("unsupported_source_rate_limit") => write_error(
            op,
            "unsupported",
            "当前的应用版本不支持哔哩漫画的请求限速，更新后即可使用",
        ),
        Err("desktop_reader") => write_error(
            op,
            "chapter_unavailable",
            "网站将本次请求识别为电脑端，未提供章节图片。可在手机原生浏览器打开原网页",
        ),
        Err(c) => write_error(
            op,
            c,
            match c {
                "not_found" => "网站未提供该作品或章节，请在网页确认是否已移除",
                "forbidden" => "网站拒绝了这次请求，请在网页确认访问状态",
                "auth_required" => "网站要求登录后访问",
                "network_error" => "无法连接到原网站，请稍后重试",
                "rate_limit" => "请求过于频繁，请稍后重试",
                "challenge_required" => "网站要求完成验证，请先打开网页",
                "chapter_unavailable" => "网页没有提供正文图片，可能受访问权限限制，请在网页确认",
                "chapter_navigation_missing" => {
                    "章节跳转信息不完整，请更新目录后重试或打开原网页"
                }
                _ => "书源处理失败，请稍后重试或在原网页核对",
            },
        ),
    }
}
fn digits(s: &[u8], out: &mut [u8]) -> R<usize> {
    let mut n = 0;
    let mut i = 0;
    while i < s.len() {
        if s[i..].len() >= 3 && s[i..i + 2] == [0xef, 0xbc] && (0x90..=0x99).contains(&s[i + 2]) {
            w(out, &mut n, &[b'0' + s[i + 2] - 0x90])?;
            i += 3
        } else {
            w(out, &mut n, &s[i..i + 1])?;
            i += 1
        }
    }
    Ok(n)
}
fn detail_id(p: &[u8]) -> R<&[u8]> {
    let p = p.strip_prefix(BASE).unwrap_or(p);
    let id = p
        .strip_prefix(b"/detail/")
        .and_then(|v| v.strip_suffix(b".html"))
        .ok_or("parse_error")?;
    positive(id).map_err(|_| "parse_error")?;
    Ok(id)
}
fn canonical_detail_id(url: &[u8]) -> R<&[u8]> {
    let path = url.strip_prefix(BASE).filter(|path| path.starts_with(b"/detail/")).ok_or("invalid_request")?;
    let route = path.split(|b| matches!(b, b'?' | b'#')).next().ok_or("invalid_request")?;
    detail_id(route)
}
const SITE_COVER_PREFIX: &[u8] = b"https://www.bilimanga.net/files/cartoon/image/";
const CDN_COVER_PREFIX: &[u8] = b"https://c.motiezw.com/";

fn cover_owner(raw: &[u8]) -> R<&[u8]> {
    let mut parts = raw.splitn(3, |c| *c == b'/');
    let bucket = parts.next().ok_or("invalid_request")?;
    if bucket.is_empty() || !bucket.iter().all(u8::is_ascii_digit) {
        return Err("invalid_request");
    }
    let owner = parts.next().ok_or("invalid_request")?;
    positive(owner)?;
    let mut parts = parts.next().ok_or("invalid_request")?.splitn(2, |c| *c == b'?');
    let file = parts.next().ok_or("invalid_request")?;
    let base = file.strip_suffix(b".jpg").ok_or("invalid_request")?;
    let variant = base.strip_prefix(owner).ok_or("identity_mismatch")?;
    if !matches!(variant, b"" | b"s" | b"l") {
        return Err("identity_mismatch");
    }
    if let Some(stamp) = parts.next() {
        if stamp.is_empty() || !stamp.iter().all(u8::is_ascii_digit) {
            return Err("invalid_request");
        }
    }
    Ok(owner)
}

// The CDN rejects image clients on some networks. The site's first-party route
// serves the same cover path, including its size variant and cache timestamp.
fn public_cover_url<'a>(url: &'a [u8], owner: &[u8], out: &'a mut [u8]) -> R<&'a [u8]> {
    let raw = url.strip_prefix(SITE_COVER_PREFIX)
        .or_else(|| url.strip_prefix(CDN_COVER_PREFIX))
        .ok_or("invalid_request")?;
    if cover_owner(raw)? != owner {
        return Err("identity_mismatch");
    }
    if url.starts_with(SITE_COVER_PREFIX) {
        return Ok(url);
    }
    path(SITE_COVER_PREFIX, raw, b"", out)
}

fn body_image(url: &[u8], owner: &[u8], expected_chapter: Option<&[u8]>) -> R<()> {
    let path = url.strip_prefix(b"https://i.motiezw.com/")
        .or_else(|| url.strip_prefix(b"https://w.motiezw.com/"))
        .and_then(|path| path.strip_suffix(b".avif").or_else(|| path.strip_suffix(b".jpg")))
        .ok_or("invalid_request")?;
    // Keep accepting saved content-hash URLs, which carry no work or chapter ID.
    if let Some(hash) = path.strip_prefix(b"img/") {
        return (hash.len() == 32 && hash.iter().all(u8::is_ascii_hexdigit))
            .then_some(())
            .ok_or("invalid_request");
    }

    // The current site also serves /bucket/work/chapter/image-id. The bucket
    // is provider-owned. Validate IDs from the actual image URL and reader page.
    let mut segments = path.split(|byte| *byte == b'/');
    let (Some(bucket), Some(work), Some(chapter), Some(image), None) =
        (segments.next(), segments.next(), segments.next(), segments.next(), segments.next())
    else {
        return Err("invalid_request");
    };
    if bucket != b"0" {
        positive(bucket)?;
    }
    positive(chapter)?;
    positive(image)?;
    if work != owner || expected_chapter.is_some_and(|expected| expected != chapter) {
        return Err("identity_mismatch");
    }
    Ok(())
}

fn write_cover(out: &mut [u8], n: &mut usize, url: &[u8], owner: &[u8], direct_headers: bool) -> R<()> {
    w(out, n, b"{\"kind\":\"url\",\"url\":")?;
    let mut resolved = [0; 8192];
    let public_url = public_cover_url(url, owner, &mut resolved);
    q(out, n, public_url.unwrap_or(url))?;
    if direct_headers && public_url.is_ok() {
        write_public_image_headers(out, n)?;
        w(out, n, b"}")?;
    }
    w(out, n, b"}")
}

fn write_public_image_headers(out: &mut [u8], n: &mut usize) -> R<()> {
    w(out, n, b",\"headers\":{\"Referer\":\"https://www.bilimanga.net/\",\"Accept\":")?;
    q(out, n, IMAGE_ACCEPT)?;
    w(out, n, b",\"User-Agent\":")?;
    q(out, n, UA)
}

fn write_list_card_fields(o: &mut [u8], n: &mut usize, id: &[u8], title: &[u8], cover: &[u8], direct_headers: bool) -> R<()> {
    if title.is_empty() {
        return Err("parse_error");
    };
    let mut cb = [0; 4096];
    let cover = absolute(cover, &mut cb)?;
    w(o, n, b"{\"id\":\"bilimanga:")?;
    w(o, n, id)?;
    w(o, n, b"\",\"title\":")?;
    q(o, n, title)?;
    w(o, n, b",\"cover\":")?;
    write_cover(o, n, cover, id, direct_headers)?;
    w(o, n, b",\"contentRating\":\"suggestive\"")
}
struct SearchChallenge {
    request_id: [u8; 64],
    request_id_len: usize,
}

fn list(r: &[u8], search_challenge: Option<&mut SearchChallenge>) -> R<usize> {
    require_request_policy(r)?;
    let a = args(r);
    let mut qb = [0; 16384];
    let query = trim_ascii(protocol::text(a, b"query", &mut qb)?.unwrap_or(b""));
    let search = search_challenge.is_some();
    if let Some(challenge) = search_challenge.filter(|_| !query.is_empty()) {
        // Public canonical work links resolve directly, before visitor search.
        if let Ok(id) = canonical_detail_id(query) {
            let out = payload_buf();
            let mut n = 0;
            w(out, &mut n, b"{\"items\":[")?;
            write_detail(r, id, out, &mut n)?;
            w(out, &mut n, b"],\"page\":{\"nextCursor\":null,\"hasMore\":false}}")?;
            return Ok(n);
        }
        return keyword_search(r, query, challenge);
    }
    let page = request_page_number(r);
    let mut p = [0; 2048];
    let mut pn = 0;
    let filters = json_object_member(a, b"filters").unwrap_or(b"{}");
    let listing = extract_json_string(a, b"listingId");
    if search || matches!(listing, Some(b"filter" | b"lightNovel")) {
        w(&mut p, &mut pn, b"/filter/")?;
        for (i, key) in [
            b"sort".as_slice(),
            b"theme",
            b"status",
            b"anime",
            b"region",
            b"type",
            b"time",
            b"novel",
        ]
        .iter()
        .enumerate()
        {
            if i > 0 {
                w(&mut p, &mut pn, b"_")?
            };
            let value = if !search && listing == Some(b"lightNovel") && *key == b"novel" {
                b"1".as_slice()
            } else {
                schema::filter_value(filters, key)?
            };
            w(&mut p, &mut pn, value)?
        }
        w(&mut p, &mut pn, b"_")?;
        num(&mut p, &mut pn, page)?;
        w(&mut p, &mut pn, b"_0_")?;
        w(&mut p, &mut pn, schema::filter_value(filters, b"year")?)?;
        w(&mut p, &mut pn, b"_")?;
        w(&mut p, &mut pn, schema::filter_value(filters, b"award")?)?;
        w(&mut p, &mut pn, b".html")?;
    } else {
        w(&mut p, &mut pn, b"/top/")?;
        let latest = extract_json_string(a, b"listingId") == Some(b"latest");
        let settings = json_object_member(r, b"settings").unwrap_or(b"{}");
        let top = if latest {
            b"lastupdate".as_slice()
        } else {
            schema::popular(settings)?
        };
        w(&mut p, &mut pn, top)?;
        w(&mut p, &mut pn, b"/")?;
        num(&mut p, &mut pn, page)?;
        w(&mut p, &mut pn, b".html")?;
    }
    let doc = fetch(&p[..pn])?;
    let kind = if p[..pn].starts_with(b"/filter/") { ListKind::Filter } else { ListKind::Ranked };
    write_manga_list(r, &doc, kind)
}

enum ListKind { Ranked, Filter, Search }
fn write_manga_list(r: &[u8], doc: &Node, kind: ListKind) -> R<usize> {
    let cards = Nodes::get(doc, b".book-layout")?;
    let page = request_page_number(r);
    let direct_headers = protocol::feature(r, b"source_public_cover_user_agent_v1");
    let out = payload_buf();
    let mut n = 0;
    w(out, &mut n, b"{\"items\":[")?;
    for i in 0..cards.n {
        let c = cards.at(i);
        let mut hb = [0; 256];
        let h = c.attr(b"href", &mut hb)?;
        let id = detail_id(h)?;
        let im = c.select(b"img")?;
        let mut tb = [0; 2048];
        let title = im.attr(b"alt", &mut tb)?;
        let mut cb = [0; 4096];
        let cover = im.attr(b"data-src", &mut cb)?;
        if i > 0 {
            w(out, &mut n, b",")?
        };
        write_list_card_fields(out, &mut n, id, title, cover, direct_headers)?;
        // Author is on the same card; preserve legacy fields and avoid a
        // per-work detail request. No author means retain host fallback.
        if protocol::feature(r, koma_source_sdk::list_info::HOST_FEATURE) {
            if let Ok(author_node) = c.select(b".book-author") {
                let mut info = [0u8; 513];
                if let Ok(author) = author_node.text(&mut info) {
                    let author = trim_ascii(author);
                    if !author.is_empty() && author != title {
                        let _ = koma_source_sdk::list_info::append(out, &mut n, r, &[
                            koma_source_sdk::list_info::ListInfo::Text { text: author, label: None },
                        ]);
                    }
                }
            }
        }
        w(out, &mut n, b"}")?;
    }
    let more = match kind {
        ListKind::Ranked => cards.n == 50,
        ListKind::Filter => {
            if let (Ok(last), Ok(cur)) = (doc.select(b"#pagelink > .last"), doc.select(b"#pagelink > strong")) {
                let mut total = [0; 32];
                let mut current = [0; 32];
                positive(last.text(&mut total)?).unwrap_or(0) > positive(cur.text(&mut current)?).unwrap_or(0)
            } else {
                false
            }
        }
        ListKind::Search => {
            if let Ok(label) = doc.select(b"#pagelink > span") {
                let mut text = [0; 256];
                has_search_next(label.text(&mut text)?)
            } else {
                false
            }
        }
    };
    w(out, &mut n, b"],\"page\":{\"nextCursor\":")?;
    if more {
        w(out, &mut n, b"\"")?;
        num(out, &mut n, page + 1)?;
        w(out, &mut n, b"\"")?
    } else {
        w(out, &mut n, b"null")?
    };
    w(
        out,
        &mut n,
        if more {
            b",\"hasMore\":true}}"
        } else {
            b",\"hasMore\":false}}"
        },
    )?;
    Ok(n)
}
fn has_search_next(label: &[u8]) -> bool {
    let start = "第".as_bytes();
    let Some(at) = find_subslice(label, start) else { return false; };
    let mut parts = label[at + start.len()..].splitn(2, |b| *b == b'/');
    let Some(current) = parts.next().and_then(|v| positive(v).ok()) else { return false; };
    let Some(tail) = parts.next() else { return false; };
    let end = find_subslice(tail, "页".as_bytes()).or_else(|| find_subslice(tail, "頁".as_bytes()));
    end.and_then(|i| positive(&tail[..i]).ok()).is_some_and(|last| current < last)
}

fn automatic_search_enabled(r: &[u8]) -> bool {
    let settings = json_object_member(r, b"settings").unwrap_or(b"{}");
    protocol::direct(settings, b"SOLVE_CAPTCHA").ok().flatten().is_some_and(|value| matches!(value, b"true" | b"\"true\""))
        && protocol::feature(r, b"source_http_bytes_v1")
        && protocol::feature(r, b"source_http_cookie_session_v1")
}

fn search_http(r: &[u8], target: &[u8], form: Option<&[u8]>, image: bool) -> R<Response<'static>> {
    let req = http_req_buf();
    if image && protocol::feature(r, b"source_http_body_v1") && protocol::feature(r, b"source_body_v1") {
        // Preserve the already-verified search image request identity. Changing
        // only the data channel must not silently change the site's headers.
        let headers = [Header { name: b"User-Agent", value: UA },
            Header { name: b"Referer", value: b"https://www.bilimanga.net/" },
            Header { name: b"Accept", value: DOCUMENT_ACCEPT },
            Header { name: b"Sec-CH-UA", value: CHROME_BRANDS },
            Header { name: b"Accept-Language", value: b"zh" },
            Header { name: b"Sec-CH-UA-Mobile", value: b"?1" },
            Header { name: b"Sec-CH-UA-Platform", value: b"\"Android\"" },
            Header { name: b"Sec-Fetch-Site", value: b"same-origin" },
            Header { name: b"Sec-Fetch-Mode", value: b"navigate" },
            Header { name: b"Sec-Fetch-User", value: b"?1" },
            Header { name: b"Sec-Fetch-Dest", value: b"document" },
            Header { name: b"Upgrade-Insecure-Requests", value: b"1" },
            Header { name: b"Cookie", value: b"night=1" }];
        let mut request = RequestSpec::get(target);
        request.headers = &headers; request.response = ResponseKind::BodyRef;
        request.session = SessionRef::SourceCookies;
        return send_http(request.encode(req)?.as_json());
    }
    let mut n = 0;
    write_document_request(req, &mut n, target, DocumentRequest::Search {
        track_document_challenge: protocol::feature(r, b"source_http_challenge_cause_v1"),
        include_response_url: !image && protocol::feature(r, b"source_http_response_metadata_v1"),
    }, if form.is_some() { b"POST" } else { b"GET" })?;
    // All requests of this flow use the source's own native HTTP Cookie jar.
    // The source sees image bytes but never extracts a browser/account cookie.
    n -= 1;
    w(req, &mut n, br#","session":"source""#)?;
    if image {
        w(req, &mut n, br#","responseKind":"bodyBytes""#)?;
    }
    if let Some(form) = form {
        // Content-Type must be in the existing headers object.
        let headers_end = find_subslice(&req[..n], b"},").unwrap_or(n - 1);
        const CONTENT_TYPE: &[u8] = br#","Content-Type":"application/x-www-form-urlencoded""#;
        if n + CONTENT_TYPE.len() > req.len() { return Err("capacity_exceeded"); }
        req.copy_within(headers_end..n, headers_end + CONTENT_TYPE.len());
        req[headers_end..headers_end + CONTENT_TYPE.len()].copy_from_slice(CONTENT_TYPE);
        n += CONTENT_TYPE.len();
        w(req, &mut n, br#","body":"#)?;
        q(req, &mut n, form)?;
    }
    w(req, &mut n, b"}")?;
    send_http(&req[..n])
}

fn search_document(r: &[u8], route: &[u8], challenge: &mut SearchChallenge) -> R<(Response<'static>, Node)> {
    let automatic = automatic_search_enabled(r);
    let (mut response, size) = if automatic {
        let response = search_http(r, route, None, false)?;
        let size = response.decode_body_into(body_buf())?;
        (response, size)
    } else {
        fetch_document(route, DocumentRequest::Search {
            track_document_challenge: protocol::feature(r, b"source_http_challenge_cause_v1"),
            include_response_url: protocol::feature(r, b"source_http_response_metadata_v1"),
        })?
    };
    let mut doc = parse_document(&body_buf()[..size])?;
    // Upstream makes at most three recognition/submission attempts. Exhaustion
    // preserves the final form as a normal manual verification request.
    for attempt in 0..=3 {
        let Ok(form) = doc.select(b"form:has(input[name=search_code])") else { return Ok((response, doc)); };
        if let Ok(Some(id)) = protocol::text(response.as_json(), b"challengeRequestId", &mut challenge.request_id) {
            challenge.request_id_len = id.len();
        }
        if !automatic || attempt == 3 { return Err("search_captcha_required"); }
        let mut current_url = [0; 8192];
        let location = response.final_url(&mut current_url).ok().flatten().unwrap_or(route);
        let mut action_buf = [0; 8192];
        let action = form.attr(b"action", &mut action_buf).unwrap_or(b"");
        let action = if action.is_empty() { location } else { action };
        let mut target_buf = [0; 8192];
        let target = absolute(action, &mut target_buf)?;
        if !target.starts_with(BASE) || target.get(BASE.len()) != Some(&b'/') { return Err("parse_error"); }
        let mut image_buf = [0; 8192];
        let image = form.select(b"img")?.attr(b"src", &mut image_buf)?;
        let mut image_url = [0; 8192];
        let image = absolute(image, &mut image_url)?;
        if !image.starts_with(BASE) || image.get(BASE.len()) != Some(&b'/') { return Err("parse_error"); }
        let image_response = search_http(r, image, None, true)?;
        static mut IMAGE: [u8; 65536] = [0; 65536];
        let image = unsafe { &mut *core::ptr::addr_of_mut!(IMAGE) };
        let size = if protocol::feature(r, b"source_http_body_v1") && protocol::feature(r, b"source_body_v1") {
            let reference = image_response.body_ref()?;
            if reference.len() > image.len() { reference.close()?; return Err("capacity_exceeded"); }
            let size = reference.read(0, image, http_out());
            let closed = reference.close();
            closed?; size?
        } else { image_response.body_bytes_into(image)? };
        let code = match search_captcha::solve(&image[..size]) {
            Ok(code) => code,
            Err(_) => return Err("search_captcha_required"),
        };
        let hidden = Nodes::get(&form, b"input[type=hidden]")?;
        let mut body = [0; 16384];
        let mut n = 0;
        for i in 0..hidden.n {
            let node = hidden.at(i);
            let mut name_buf = [0; 1024];
            let mut value_buf = [0; 4096];
            let name = node.attr(b"name", &mut name_buf)?;
            let value = node.attr(b"value", &mut value_buf)?;
            if i > 0 { w(&mut body, &mut n, b"&")?; }
            if !write_url_encoded(&mut body, &mut n, name) { return Err("capacity_exceeded"); }
            w(&mut body, &mut n, b"=")?;
            if !write_url_encoded(&mut body, &mut n, value) { return Err("capacity_exceeded"); }
        }
        if n > 0 { w(&mut body, &mut n, b"&")?; }
        w(&mut body, &mut n, b"search_code=")?;
        w(&mut body, &mut n, &code)?;
        response = search_http(r, target, Some(&body[..n]), false)?;
        let size = response.decode_body_into(body_buf())?;
        doc = parse_document(&body_buf()[..size])?;
    }
    Err("search_captcha_required")
}

fn keyword_search(r: &[u8], query: &[u8], challenge: &mut SearchChallenge) -> R<usize> {
    let mut route = [0; 6144];
    let mut n = 0;
    w(&mut route, &mut n, b"/search/")?;
    if !write_url_encoded(&mut route, &mut n, query) {
        return Err("invalid_request");
    }
    w(&mut route, &mut n, b"_")?;
    num(&mut route, &mut n, request_page_number(r))?;
    w(&mut route, &mut n, b".html")?;
    let (response, doc) = search_document(r, &route[..n], challenge)?;

    // The site can redirect an exact match straight to a detail document.
    // The public catalogue link identifies the work when the transport
    // follows that redirect without returning its final URL.
    if doc.select(b"h1.book-title").is_ok() {
        let mut final_url = [0; 8192];
        let id = response.final_url(&mut final_url).ok().flatten()
            .and_then(|url| canonical_detail_id(url).ok());
        let mut catalogue_url = [0; 256];
        let id = match id {
            Some(id) => id,
            // Old hosts do not report the destination, so keep the existing
            // public catalogue link as the fallback identity.
            None => {
                let catalogue = doc.select(b".book-detail-btn a#btnReadBook")?.attr(b"href", &mut catalogue_url)?;
                let id = catalogue.strip_prefix(BASE).unwrap_or(catalogue)
                    .strip_prefix(b"/read/").and_then(|path| path.strip_suffix(b"/catalog"))
                    .ok_or("parse_error")?;
                positive(id).map_err(|_| "parse_error")?;
                id
            }
        };
        let out = payload_buf();
        let mut n = 0;
        w(out, &mut n, b"{\"items\":[")?;
        write_detail_fields(r, id, out, &mut n, &doc)?;
        w(out, &mut n, b"],\"page\":{\"nextCursor\":null,\"hasMore\":false}}")?;
        return Ok(n);
    }
    write_manga_list(r, &doc, ListKind::Search)
}

fn detail(r: &[u8]) -> R<usize> {
    require_request_policy(r)?;
    let out = payload_buf();
    let mut n = 0;
    w(out, &mut n, b"{\"manga\":")?;
    write_detail(r, mid(r)?, out, &mut n)?;
    w(out, &mut n, b"}")?;
    Ok(n)
}
fn write_detail(r: &[u8], id: &[u8], out: &mut [u8], n: &mut usize) -> R<()> {
    let mut p = [0; 256];
    let d = fetch(manga_path(id, &mut p)?)?;
    write_detail_fields(r, id, out, n, &d)
}
fn write_detail_fields(r: &[u8], id: &[u8], out: &mut [u8], n: &mut usize, d: &Node) -> R<()> {
    let mut p = [0; 256];
    let mut tb = [0; 2048];
    let title = d.select(b".book-title")?.text(&mut tb)?;
    let mut cb = [0; 4096];
    let cover_node = d.select(b".book-cover")?;
    let cover = cover_node.attr(b"src", &mut cb)?;
    let mut cb2 = [0; 4096];
    let cover = absolute(cover, &mut cb2)?;
    w(out, n, b"{\"id\":\"bilimanga:")?;
    w(out, n, id)?;
    w(out, n, b"\",\"title\":")?;
    q(out, n, title)?;
    w(out, n, b",\"cover\":")?;
    write_cover(out, n, cover, id, protocol::feature(r, b"source_public_cover_user_agent_v1"))?;
    w(out, n, b",\"authors\":[")?;
    let author = d.select(b".illname").or_else(|_| d.select(b".authorname"));
    if let Ok(a) = author {
        let mut b = [0; 2048];
        q(out, n, a.text(&mut b)?)?
    };
    w(out, n, b"],\"artists\":[")?;
    if let Ok(a) = d.select(b".authorname") {
        let mut b = [0; 2048];
        q(out, n, a.text(&mut b)?)?
    };
    w(
        out,
        n,
        b"],\"contentRating\":\"suggestive\",\"description\":\"",
    )?;
    let settings = json_object_member(r, b"settings").unwrap_or(b"{}");
    let desc = json_object_member(settings, b"DESCRIPTION");
    let enabled = |x: &[u8]| desc.map(|s| contains_bytes(s, x)).unwrap_or(true);
    if enabled(b"\"A\"") {
        if let Ok(a) = d.select(b".notice") {
            let mut b = [0; 16384];
            let t = a.text(&mut b)?;
            if !append_json_escaped(out, n, b"> ")
                || !append_json_escaped(out, n, t)
                || !append_json_escaped(out, n, b"\n\n")
            {
                return Err("capacity_exceeded");
            }
        }
    }
    let mut b = [0; 65536];
    let t = d.select(b"#bookSummary > content")?.text(&mut b)?;
    if !append_json_escaped(out, n, t) {
        return Err("capacity_exceeded");
    };
    if enabled(b"\"B\"") {
        if let Ok(a) = d.select(b".backupname") {
            let mut b = [0; 4096];
            let t = a.text(&mut b)?;
            if !append_json_escaped(out, n, "\n\n\n***别名**：".as_bytes())
                || !append_json_escaped(out, n, t)
                || !append_json_escaped(out, n, b"* ")
            {
                return Err("capacity_exceeded");
            }
        }
    }
    if enabled(b"\"C\"") {
        let a = Nodes::get(d, b".book-detail-btn .btn-group-cell > a")?;
        for i in 0..a.n {
            let a = a.at(i);
            let mut b = [0; 128];
            if a.text(&mut b)? == "輕小說".as_bytes() {
                let mut h = [0; 1024];
                let h = a.attr(b"href", &mut h)?;
                if let Some(k) = h.iter().position(|x| *x == b'?') {
                    let novel = &h[k + 1..];
                    positive(novel).map_err(|_| "parse_error")?;
                    for x in ["\n\n\n***[跳轉至「哔哩轻小说」上的同名小說](https://www.bilinovel.com/novel/".as_bytes(),novel,b".html)*** "]{if !append_json_escaped(out,n,x){return Err("capacity_exceeded")}}
                }
            }
        }
    }
    w(out, n, b"\",\"tags\":[")?;
    let tags = Nodes::get(d, b".tag-small, .book-meta em")?;
    let mut count = 0;
    let mut status = b"unknown".as_slice();
    for i in 0..tags.n {
        let node = tags.at(i);
        let mut b = [0; 2048];
        let t = node.text(&mut b)?;
        if t == "連載中".as_bytes() {
            status = b"ongoing";
            continue;
        };
        if t == "已完結".as_bytes() {
            status = b"completed";
            continue;
        };
        if contains_bytes(t, "收藏".as_bytes()) || contains_bytes(t, "推薦".as_bytes()) {
            continue;
        };
        if count > 0 {
            w(out, n, b",")?
        };
        q(out, n, t)?;
        count += 1
    }
    w(out, n, b"],\"status\":")?;
    q(out, n, status)?;
    w(out, n, b",\"links\":[{\"kind\":\"source\",\"url\":\"")?;
    w(out, n, BASE)?;
    w(out, n, manga_path(id, &mut p)?)?;
    w(out, n, b"\"}]}")
}
fn valid_chapter<'a>(p: &'a [u8], mid: &[u8]) -> R<&'a [u8]> {
    let p = p.strip_prefix(BASE).unwrap_or(p);
    let v = p.strip_prefix(b"/read/").ok_or("parse_error")?;
    let k = v.iter().position(|x| *x == b'/').ok_or("parse_error")?;
    if &v[..k] != mid {
        return Err("identity_mismatch");
    };
    chapter_filename(&v[k + 1..]).map_err(|_| "parse_error")?;
    Ok(v)
}
fn catalogue_date(doc: &Node) -> Option<[u8; 25]> {
    // Mihon uses the update date in the catalogue heading for all its chapters.
    let heading = doc.select(b".chapter-sub-title").ok()?;
    let mut text = [0; 512];
    let text = heading.text(&mut text).ok()?;
    let (year, month, day) = text
        .split(|c| !c.is_ascii_digit() && *c != b'-')
        .find_map(|part| {
            let mut fields = part.split(|c| *c == b'-');
            let (year, month, day) = (fields.next()?, fields.next()?, fields.next()?);
            (year.len() == 4 && (1..=2).contains(&month.len()) && (1..=2).contains(&day.len())
                && fields.next().is_none())
                .then_some((year, month, day))
        })?;
    let number = |s: &[u8]| core::str::from_utf8(s).ok()?.parse::<u16>().ok();
    let (year_number, month, day) = (number(year)?, number(month)?, number(day)?);
    if year_number == 0 {
        return None;
    }
    let last_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year_number % 4 == 0 && (year_number % 100 != 0 || year_number % 400 == 0) => 29,
        2 => 28,
        _ => return None,
    };
    if day == 0 || day > last_day {
        return None;
    }
    let mut date = *b"0000-00-00T00:00:00+08:00";
    date[..4].copy_from_slice(year);
    date[5..7].copy_from_slice(&[b'0' + (month / 10) as u8, b'0' + (month % 10) as u8]);
    date[8..10].copy_from_slice(&[b'0' + (day / 10) as u8, b'0' + (day % 10) as u8]);
    Some(date)
}
fn chapter_group(
    o: &mut [u8],
    n: &mut usize,
    doc: &Node,
    mid: &[u8],
    volume: &[u8],
    date: Option<&[u8]>,
    written: &mut usize,
) -> R<()> {
    let a = Nodes::get(doc, b".chapter-li-a")?;
    for i in (0..a.n).rev() {
        let node = a.at(i);
        let mut h = [0; 512];
        let href = node.attr(b"href", &mut h)?;
        let mut pb = [0; 512];
        let mut pn = 0;
        if href == b"javascript:cid(1)" {
            let j = if i == 0 { 1 } else { i - 1 };
            if j >= a.n {
                return Err("chapter_navigation_missing");
            };
            let neighbor = a.at(j);
            let mut nb = [0; 512];
            let anchor = neighbor.attr(b"href", &mut nb)?;
            w(&mut pb, &mut pn, valid_chapter(anchor, mid)?)?;
            w(&mut pb, &mut pn, if i == 0 { b"#prev" } else { b"#next" })?;
        } else {
            w(&mut pb, &mut pn, valid_chapter(href, mid)?)?;
        }
        let mut t = [0; 4096];
        let t = node.text(&mut t)?;
        let mut half = [0; 4096];
        let len = digits(t, &mut half)?;
        if len == 0 {
            return Err("parse_error");
        };
        if *written > 0 {
            w(o, n, b",")?
        };
        w(o, n, b"{\"id\":\"bilimanga-read:")?;
        w(o, n, &pb[..pn])?;
        w(o, n, b"\",\"mangaId\":\"bilimanga:")?;
        w(o, n, mid)?;
        w(o, n, b"\",\"title\":")?;
        q(o, n, &half[..len])?;
        w(
            o,
            n,
            b",\"chapterNumber\":null,\"volumeNumber\":null,\"language\":\"zh\",\"scanlator\":",
        )?;
        q(o, n, volume)?;
        if let Some(date) = date {
            w(o, n, b",\"dateUpload\":")?;
            q(o, n, date)?;
        }
        w(o, n, b"}")?;
        *written += 1;
    }
    Ok(())
}
fn chapters(r: &[u8]) -> R<usize> {
    require_request_policy(r)?;
    let id = mid(r)?;
    let mut b = [0; 256];
    let d = fetch(path(b"/read/", id, b"/catalog", &mut b)?)?;
    let mut title = [0; 2048];
    let title = d.select(b".book-title")?.text(&mut title)?;
    let date = catalogue_date(&d);
    let date = date.as_ref().map(|date| &date[..]);
    let groups = Nodes::get(&d, b".catalog-volume")?;
    let out = payload_buf();
    let mut n = 0;
    let mut written = 0;
    w(out, &mut n, b"{\"chapters\":[")?;
    if groups.n == 0 {
        chapter_group(out, &mut n, &d, id, b"", date, &mut written)?
    } else {
        for i in (0..groups.n).rev() {
            let g = groups.at(i);
            let mut t = [0; 4096];
            let bar = g.select(b".chapter-bar")?.text(&mut t)?;
            let bar = bar
                .strip_prefix(title)
                .and_then(|v| v.strip_prefix(b" "))
                .ok_or("parse_error")?;
            let mut vol = [0; 4096];
            let mut vn = 0;
            if bar.first().is_some_and(|v| v.is_ascii_digit()) {
                w(&mut vol, &mut vn, b"Vol.")?;
                w(&mut vol, &mut vn, bar)?
            } else {
                vn = digits(bar, &mut vol)?
            };
            chapter_group(out, &mut n, &g, id, &vol[..vn], date, &mut written)?
        }
    }
    if written == 0 {
        return Err("no_chapters");
    };
    w(
        out,
        &mut n,
        b"],\"page\":{\"nextCursor\":null,\"hasMore\":false}}",
    )?;
    Ok(n)
}
fn chapter_filename(filename: &[u8]) -> R<&[u8]> {
    let stem = filename.strip_suffix(b".html").ok_or("invalid_request")?;
    let chapter = stem.strip_suffix(b"_2").unwrap_or(stem);
    positive(chapter)?;
    Ok(chapter)
}

struct Chapter<'a> {
    id: &'a [u8],
    anchor: &'a [u8],
    owner: &'a [u8],
    number: &'a [u8],
    marker: Option<&'static [u8]>,
}

fn chapter_identity(id: &[u8]) -> R<Chapter<'_>> {
    let mut stored = id.splitn(2, |c| *c == b'#');
    let anchor = stored.next().ok_or("invalid_request")?;
    let marker = match stored.next() {
        None => None,
        Some(b"prev") => Some(b"url_previous:'".as_slice()),
        Some(b"next") => Some(b"url_next:'".as_slice()),
        _ => return Err("invalid_request"),
    };
    let mut parts = anchor.splitn(2, |c| *c == b'/');
    let owner = parts.next().ok_or("invalid_request")?;
    positive(owner)?;
    let number = chapter_filename(parts.next().ok_or("invalid_request")?)?;
    Ok(Chapter { id, anchor, owner, number, marker })
}

fn optional_image_owner(a: &[u8], owner: &[u8]) -> R<()> {
    if let Some(id) = protocol::raw_string(a, b"mangaId")? {
        if id.strip_prefix(b"bilimanga:") != Some(owner) {
            return Err("identity_mismatch");
        }
    }
    let mut route = [0; 1024];
    if let Some(route) = protocol::text(a, b"mangaUrl", &mut route)? {
        // Koma 用 source:// 记录书架作品位置，它不是网站地址，不能按详情路由校验。
        // 书架续读时作品身份已由上面的 mangaId 约束，图片请求也不会带这个 locator。
        if !route.starts_with(b"source://") && canonical_detail_id(route) != Ok(owner) {
            return Err("identity_mismatch");
        }
    }
    Ok(())
}

fn navigation_target<'a>(body: &'a [u8], marker: &[u8], mid: &[u8]) -> R<&'a [u8]> {
    let start = find_subslice(body, marker).ok_or("chapter_navigation_missing")? + marker.len();
    let end = body[start..]
        .iter()
        .position(|x| *x == b'\'')
        .ok_or("chapter_navigation_missing")?
        + start;
    valid_chapter(&body[start..end], mid).map_err(|_| "chapter_navigation_missing")
}

fn restore_reader_order(images: &mut [i32], body: &[u8]) -> R<()> {
    const FIXED_PAGES: usize = 5;
    let Some(tail) = images.get_mut(FIXED_PAGES..) else {
        return Ok(());
    };
    if tail.len() < 2 {
        return Ok(());
    }

    let params_start = find_subslice(body, b"ReadParams=").ok_or("parse_error")?;
    let params = &body[params_start..];
    let params = &params[..find_subslice(params, b"</script>").unwrap_or(params.len())];
    let key = b"chapterid:'";
    let seed_start = find_subslice(params, key).ok_or("parse_error")? + key.len();
    let seed = params[seed_start..].split(|byte| *byte == b'\'').next().unwrap_or_default();
    let chapter_id = positive(seed).map_err(|_| "parse_error")? as u64;

    // The website leaves the first five images alone and shuffles the rest by
    // chapter ID. Invert those swaps before assigning the page IDs and indices.
    // Use the seed from the site's chapterlog.js (ab-4f0c72ac850f7efe436249ae).
    // The older Keiyoushi parameters place the same pictures at different indices.
    let mut swaps = [0u16; 8192];
    let mut state = chapter_id * 689 + 149;
    for i in (1..tail.len()).rev() {
        state = (state * 9302 + 49397) % 233280;
        swaps[i] = (state * (i as u64 + 1) / 233280) as u16;
    }
    for (i, &j) in swaps[..tail.len()].iter().enumerate().skip(1) {
        tail.swap(i, usize::from(j));
    }
    Ok(())
}

fn pages(r: &[u8]) -> R<usize> {
    require_request_policy(r)?;
    let a = args(r);
    let chapter_id = string(a, b"chapterId")?.strip_prefix(b"bilimanga-read:").ok_or("invalid_request")?;
    let chapter = chapter_identity(chapter_id)?;
    optional_image_owner(a, chapter.owner)?;
    let mut pb = [0; 1024];
    let path_to_anchor = path(b"/read/", chapter.anchor, b"", &mut pb)?;
    let mut next = [0; 1024];
    let reader_path = if let Some(marker) = chapter.marker {
        // The old persisted fragment is a local instruction, never an HTTP URL.
        // The actual navigation response controls the second same-title request.
        let (_, size) = fetch_document(path_to_anchor, DocumentRequest::Neighbor)?;
        let body = &body_buf()[..size];
        let probe = parse_document(body)?;
        let target = navigation_target(body, marker, chapter.owner)?;
        let stem = target.strip_suffix(b".html").ok_or("chapter_navigation_missing")?;
        let (stem, suffix) = if stem.ends_with(b"_2") {
            (stem, b".html".as_slice())
        } else {
            (stem, b"_2.html".as_slice())
        };
        let path_to_target = path(b"/read/", stem, suffix, &mut next)?;
        drop(probe);
        path_to_target
    } else {
        path_to_anchor
    };
    let filename = reader_path.rsplit(|byte| *byte == b'/').next().ok_or("invalid_request")?;
    let resolved_chapter = chapter_filename(filename)?;
    let (_, size) = fetch_document(reader_path, DocumentRequest::Direct)?;
    let body = &body_buf()[..size];
    let d = parse_document(body)?;
    let mut images = Nodes::get(&d, b".imagecontent")?;
    if images.n == 0 {
        if let Ok(content) = d.select(b"#acontentz") {
            let mut notice = [0; 8192];
            let notice = content.text(&mut notice)?;
            if contains_bytes(notice, "電腦端".as_bytes()) || contains_bytes(notice, "电脑端".as_bytes()) {
                return Err("desktop_reader");
            }
        }
        return Err("parse_error");
    }
    restore_reader_order(&mut images.ids[..images.n], body)?;
    let out = payload_buf();
    let mut n = 0;
    w(out, &mut n, b"{\"pages\":[")?;
    for i in 0..images.n {
        let node = images.at(i);
        let mut ub = [0; 4096];
        let u = node.attr(b"data-src", &mut ub)?;
        body_image(u, chapter.owner, Some(resolved_chapter)).map_err(|_| "parse_error")?;
        if i > 0 {
            w(out, &mut n, b",")?
        };
        w(out, &mut n, b"{\"id\":\"bilimanga-page:")?;
        w(out, &mut n, chapter.id)?;
        w(out, &mut n, b":")?;
        num(out, &mut n, i)?;
        w(out, &mut n, b"\",\"index\":")?;
        num(out, &mut n, i)?;
        w(out, &mut n, b",\"image\":{\"kind\":\"url\",\"url\":")?;
        q(out, &mut n, u)?;
        w(out, &mut n, b"}}")?;
    }
    w(out, &mut n, b"]}")?;
    Ok(n)
}
fn run_search(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("search", c, "invalid request");
    }
    let mut challenge = SearchChallenge { request_id: [0; 64], request_id_len: 0 };
    let search = list(r, Some(&mut challenge));
    if matches!(search, Err("search_captcha_required")) {
        let request_id = &challenge.request_id[..challenge.request_id_len];
        let message = if request_id.is_empty() {
            "請在驗證頁搜尋同一關鍵字並輸入圖片驗證碼，完成後回來重試"
        } else {
            "請輸入圖片驗證碼，完成後回來重試"
        };
        const SEARCH_DOCUMENT: &[u8] = b"search_document";
        // A resume keeps the exact HTTP request so the Host can still consume
        // its staged response. A repeated validation can report the existing
        // error but never yields another checkpoint for the same completion.
        if protocol::feature(r, b"source_interaction_resume_v1")
            && protocol::interaction_resume_state(r, b"verification") != Some(SEARCH_DOCUMENT)
        {
            return response_buffer().write_interaction_error(
                "search", "challenge_required", message, request_id, SEARCH_DOCUMENT,
            );
        }
        return response_buffer().write_challenge("search", message, request_id);
    }
    result("search", search)
}
fn run_get_manga_list(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("get_manga_list", c, "invalid request");
    }
    result("get_manga_list", list(r, None))
}
fn run_get_manga(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("get_manga", c, "invalid request");
    }
    result("get_manga", detail(r))
}
fn run_get_chapters(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("get_chapters", c, "invalid request");
    }
    result("get_chapters", chapters(r))
}
fn run_get_pages(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("get_pages", c, "invalid request");
    }
    result("get_pages", pages(r))
}
fn fixed(op: &str, s: &[u8]) -> u32 {
    payload_buf()[..s.len()].copy_from_slice(s);
    write_success_payload(op, s.len())
}
fn run_get_listings(_: &[u8]) -> u32 {
    fixed("get_listings",r#"{"listings":[{"id":"popular","name":"热门漫画","supportsFilters":false},{"id":"latest","name":"最新更新","supportsFilters":false},{"id":"filter","name":"分类浏览","supportsFilters":false},{"id":"lightNovel","name":"轻小说改编","supportsFilters":false}]}"#.as_bytes())
}
fn run_get_home(_: &[u8]) -> u32 {
    write_error("get_home", "not_implemented", "not supported")
}
fn run_get_filters(r: &[u8]) -> u32 {
    if let Err(code) = protocol::request(r) {
        return write_error("get_filters", code, "invalid request");
    }
    // Keyword search uses a separate endpoint from the browsable /filter catalog.
    response_buffer().write_success(
        "get_filters",
        br#"{"useSearchForFilters":false,"filters":[]}"#,
    )
}
fn run_get_settings(r: &[u8]) -> u32 {
    if !protocol::feature(r, b"source_http_bytes_v1") || !protocol::feature(r, b"source_http_cookie_session_v1") {
        return fixed("get_settings", schema::SETTINGS.as_bytes());
    }
    let out = payload_buf();
    let schema = schema::SETTINGS.as_bytes();
    let mut n = 0;
    if w(out, &mut n, &schema[..schema.len() - 2]).is_err() ||
        w(out, &mut n, r#",{"id":"SOLVE_CAPTCHA","name":"自动输入搜索验证码","kind":"toggle","default":"false","description":"搜索需要验证码时自动识别并提交；关闭时在网页手动验证"}]}"#.as_bytes()).is_err() {
        return write_error("get_settings", "capacity_exceeded", "settings exceed buffer");
    }
    write_success_payload("get_settings", n)
}
fn image_request(r: &[u8]) -> R<usize> {
    require_request_policy(r)?;
    let a = args(r);
    let id = string(a, b"pageId")?;
    let mut url_buf = [0; 8192];
    let url = protocol::text(a, b"url", &mut url_buf)?.ok_or("invalid_request")?;
    let mut cover_buf = [0; 8192];
    let (url, is_cover) = if let Some(owner) = id.strip_prefix(b"bilimanga:") {
        positive(owner)?;
        optional_image_owner(a, owner)?;
        (public_cover_url(url, owner, &mut cover_buf)?, true)
    } else {
        let page = id.strip_prefix(b"bilimanga-page:").ok_or("invalid_request")?;
        let split = page.iter().rposition(|c| *c == b':').ok_or("invalid_request")?;
        let position = &page[split + 1..];
        if position != b"0" {
            positive(position)?;
        }
        let chapter = chapter_identity(&page[..split])?;
        optional_image_owner(a, chapter.owner)?;
        // Saved neighbor IDs hold the anchor. get_pages already checked the
        // resolved chapter against the real navigation target before emitting these URLs.
        let chapter_number = chapter.marker.is_none().then_some(chapter.number);
        body_image(url, chapter.owner, chapter_number)?;
        (url, false)
    };
    let out = payload_buf();
    let mut n = 0;
    w(out, &mut n, b"{\"url\":")?;
    q(out, &mut n, url)?;
    write_public_image_headers(out, &mut n)?;
    w(out, &mut n, b",\"Accept-Language\":\"zh\",\"Sec-CH-UA\":")?;
    q(out, &mut n, CHROME_BRANDS)?;
    w(out, &mut n, br#","Sec-CH-UA-Mobile":"?1","Sec-CH-UA-Platform":"\"Android\"","Sec-Fetch-Mode":"no-cors","Sec-Fetch-Dest":"image","Sec-Fetch-Site":"#)?;
    if is_cover {
        w(out, &mut n, br#""same-origin""#)?;
    } else {
        w(out, &mut n, br#""cross-site","Sec-Fetch-Storage-Access":"active""#)?;
    }
    w(out, &mut n, b"}}")?;
    #[cfg(feature = "host-body-example")]
    if protocol::feature(r, b"source_image_body_v1") && protocol::feature(r, b"source_http_body_v1") {
        // Compile-time SDK integration example only. Keep the ordinary release
        // on native image streaming; no per-page source HTTP queue is imposed.
        // Reuse every normal image header, including the site's client hints.
        let request = http_req_buf();
        let mut request_len = 0;
        w(request, &mut request_len, &out[..n - 1])?;
        w(request, &mut request_len, br#","method":"GET","responseKind":"bodyRef","responseMetadata":{"headers":true},"timeoutMs":60000}"#)?;
        let response = send_http(&request[..request_len])?;
        let input = response.body_ref()?;
        let mut output = koma_source_sdk::body::BodyRef::create()?;
        let mut offset = 0;
        while offset < input.len() {
            let chunk = &mut body_buf()[..65536.min(input.len() - offset)];
            let length = input.read(offset, chunk, http_out())?;
            if length == 0 { return Err("invalid_response"); }
            output.write(offset, &chunk[..length], http_out())?;
            offset += length;
        }
        input.close()?;
        return output.image_result(payload_buf());
    }
    Ok(n)
}
fn run_get_image_request(r: &[u8]) -> u32 {
    if let Err(c) = protocol::request(r) {
        return write_error("get_image_request", c, "invalid request");
    }
    result("get_image_request", image_request(r))
}
koma_source_sdk::koma_source_exports!("bilimanga_source");

mod comments;
koma_source_sdk::koma_source_comments_export!(run_get_comments);

fn run_get_comments(request: &[u8]) -> u32 {
    result(koma_source_sdk::comments::OPERATION, comments::load(request, payload_buf()))
}
