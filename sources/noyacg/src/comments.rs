use super::*;
use koma_source_sdk::comments::{self, OPERATION as OP};

fn render(req: &[u8]) -> NoyResult<usize> {
    let query = comments::request(req).map_err(|code| (code, "invalid manga comments request"))?;
    if query.chapter_id.is_some() {
        return Err(("invalid_request", "NoyAcg comments belong to the manga"));
    }
    let id = manga_id_value(query.manga_id)
        .and_then(|raw| noy_identity(raw).ok())
        .filter(|value| noy_canonical(value) != b"0")
        .ok_or(("invalid_request", "invalid manga identity"))?;
    let page = comments::position(query.cursor)
        .map_err(|code| (code, "invalid comment cursor"))?
        .unwrap_or(1);
    let next = page
        .checked_add(1)
        .filter(|_| page != 0)
        .ok_or(("invalid_request", "invalid comment page"))?;
    let mut tail = [0; 64];
    let mut size = 0;
    write_bytes(&mut tail, &mut size, b"/comments?page=");
    write_usize(&mut tail, &mut size, page);
    let size = noy_get(b"/api/v4/comment/book/", id, &tail[..size], req)?;
    let body = body_slice(size);
    let data = noy_member(body, b"data")?.ok_or(noy_parse("comment data missing"))?;
    let finished = match noy_member(data, b"over")? {
        Some(b"true") => true,
        Some(b"false") => false,
        _ => return Err(noy_parse("comment pagination missing")),
    };
    let rows = noy_member(data, b"comments")?.ok_or(noy_parse("comments array missing"))?;
    let mut rows = NoyArray::new(rows)?;
    let out = payload_buf();
    let mut n = 0;
    let mut ok = write_bytes(out, &mut n, br#"{"items":["#);
    let mut written = 0;
    while let Some(row) = rows.next()? {
        let id = noy_id(row, b"cid")?;
        let author = noy_string(row, b"username")?
            .filter(|name| !name.trim_ascii().is_empty())
            .unwrap_or("未署名".as_bytes());
        let content = noy_string(row, b"content")?.ok_or(noy_parse("comment content missing"))?;
        if content.trim_ascii().is_empty() {
            continue;
        }
        ok = ok
            && (written == 0 || write_bytes(out, &mut n, b","))
            && write_bytes(out, &mut n, br#"{"id":""#)
            && write_bytes(out, &mut n, id)
            && write_bytes(out, &mut n, br#"","author":"#)
            && write_json_string_value(out, &mut n, author)
            && write_bytes(out, &mut n, br#", "content":"#)
            && write_json_string_value(out, &mut n, content);
        if let Some(raw) = noy_member(row, b"time")? {
            if let Some(text) = raw
                .strip_prefix(b"\"")
                .and_then(|value| value.strip_suffix(b"\""))
            {
                if !text.is_empty() {
                    ok = ok
                        && write_bytes(out, &mut n, br#", "createdAt":"#)
                        && write_json_string_value(out, &mut n, text);
                }
            } else if raw.iter().all(u8::is_ascii_digit) && !raw.is_empty() {
                let mut iso = [0; 20];
                let mut millis = [0; 16];
                if raw.len() <= 13 {
                    millis[..raw.len()].copy_from_slice(raw);
                    let len = if raw.len() <= 10 {
                        millis[raw.len()..raw.len() + 3].fill(b'0');
                        raw.len() + 3
                    } else {
                        raw.len()
                    };
                    if comments::utc_iso_millis(&millis[..len], &mut iso).is_some() {
                        ok = ok
                            && write_bytes(out, &mut n, br#", "createdAt":"#)
                            && write_json_string_value(out, &mut n, &iso);
                    }
                }
            }
        }
        ok = ok && write_bytes(out, &mut n, b"}");
        written += 1;
    }
    ok = ok && write_bytes(out, &mut n, b"]");
    if !finished {
        ok = ok
            && write_bytes(out, &mut n, br#", "nextCursor":""#)
            && write_usize(out, &mut n, next)
            && write_bytes(out, &mut n, b"\"");
    }
    (ok && write_bytes(out, &mut n, b"}"))
        .then_some(n)
        .ok_or(("internal_error", "comment output overflow"))
}

fn run(req: &[u8]) -> u32 {
    match render(req) {
        Ok(n) => write_success_payload(OP, n),
        Err((code, message)) => write_error(OP, code, message),
    }
}

koma_source_sdk::koma_source_comments_export!(run);
