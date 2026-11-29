// Anonymous public-reader protocol, fixed Keiyoushi lib/speedbinb 8d597e1.
// Read only the content server and page range returned for the guest request.
fn binb_decode(cid: &str, shared: &str, table: &str) -> Result<Vec<String>> {
    let seed = format!("{cid}:{shared}");
    let mut e = seed.chars().enumerate().fold(0u32, |a, (i, c)| {
        a.wrapping_add((c as u32).wrapping_shl((i % 16) as u32))
    }) & 0x7fffffff;
    if e == 0 {
        e = 0x12345678;
    }
    let mut text = String::new();
    for c in table.chars() {
        e = (e >> 1) ^ (1210056708u32 & 0u32.wrapping_sub(e & 1));
        let x = (c as u32).checked_sub(32).ok_or("parse_error")?;
        text.push(char::from_u32((x + e % 94) % 94 + 32).ok_or("parse_error")?);
    }
    serde_json::from_str(&text).map_err(|_| "parse_error")
}
fn legacy_pages(doc: &Node, target: &str) -> Result<Vec<String>> {
    let n = doc.require("#content[data-ptbinb]")?;
    let cid = n.attr("data-ptbinb-cid")?;
    if cid.is_empty() || !cid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("parse_error");
    }
    let repeated = cid.repeat((cid.len() + 15) / cid.len());
    let head = &repeated.as_bytes()[..16];
    let tail = &repeated.as_bytes()[repeated.len() - 16..];
    let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut random = [0; 16];
    koma_source_sdk::runtime::random_bytes(&mut random).map_err(|_| "internal_error")?;
    let (mut a, mut b, mut c) = (0u8, 0u8, 0u8);
    let mut shared = String::new();
    for i in 0..16 {
        let x = chars[random[i] as usize % 64];
        a ^= x;
        b ^= head[i];
        c ^= tail[i];
        shared.push(x as char);
        shared.push(chars[a.wrapping_add(b).wrapping_add(c) as usize & 63] as char);
    }
    let mut url = port_support::absolute(target, &n.attr("data-ptbinb")?)?;
    if url.host_str() != Some("manga-shinchan.com") || url.path() != "/sws/bibGetCntntInfo" {
        return Err("parse_error");
    }
    url.query_pairs_mut()
        .append_pair("cid", &cid)
        .append_pair("k", &shared)
        .append_pair(
            "dmytime",
            &koma_source_sdk::runtime::unix_time_ms()
                .map_err(|_| "internal_error")?
                .to_string(),
        );
    let j: Value = serde_json::from_str(&http(url.as_str(), None)?).map_err(|_| "parse_error")?;
    if j["result"] != 1 {
        return Err("chapter_locked");
    }
    let x = j["items"]
        .as_array()
        .and_then(|a| a.first())
        .ok_or("parse_error")?;
    if x["ContentID"] != cid || x["ServerType"] != 1 {
        return Err("parse_error");
    }
    let mut server = Url::parse(x["ContentsServer"].as_str().ok_or("parse_error")?)
        .map_err(|_| "parse_error")?;
    if server.scheme() != "https"
        || server.host_str() != Some("manga-shinchan.com")
        || !server.path().starts_with(&format!("/book_data/{cid}/"))
    {
        return Err("parse_error");
    }
    let path = format!("{}/", server.path().trim_end_matches('/'));
    server.set_path(&path);
    let ps = binb_decode(&cid, &shared, x["ptbl"].as_str().ok_or("parse_error")?)?;
    let cs = binb_decode(&cid, &shared, x["ctbl"].as_str().ok_or("parse_error")?)?;
    if ps.len() != 8 || cs.len() != 8 {
        return Err("parse_error");
    }
    let text = http(
        server
            .join("content.js")
            .map_err(|_| "parse_error")?
            .as_str(),
        None,
    )?;
    let data = text
        .trim()
        .strip_prefix("DataGet_Content(")
        .and_then(|s| s.rsplit_once(')').map(|x| x.0))
        .ok_or("parse_error")?;
    let data: Value = serde_json::from_str(data).map_err(|_| "parse_error")?;
    if data["result"] != 1 {
        return Err("chapter_unavailable");
    }
    let t = data["ttx"].as_str().ok_or("parse_error")?;
    let case = t
        .split_once("<t-case")
        .and_then(|(_, s)| s.split_once('>').map(|(_, s)| s))
        .and_then(|s| s.split_once("</t-case>").map(|(s, _)| s))
        .ok_or("parse_error")?;
    let page = Node::parse(case)?;
    let mut out = Vec::new();
    for n in page.all("t-img[src]")? {
        let src = n.attr("src")?;
        if !src.starts_with("images/") || src.contains("..") || src.contains('?') {
            return Err("parse_error");
        }
        let file = src.rsplit('/').next().ok_or("parse_error")?;
        let mut sums = [0usize; 2];
        for (i, b) in file.bytes().enumerate() {
            sums[i % 2] += b as usize;
        }
        let s = &ps[sums[0] % 8];
        let u = &cs[sums[1] % 8];
        if !s.starts_with("=8-8-4-") || !u.starts_with("=8-8+4-") {
            return Err("parse_error");
        }
        let mut image = server
            .join(&format!(
                "{src}/{}",
                if data["ImageClass"] == "singlequality" {
                    "M.jpg"
                } else {
                    "M_H.jpg"
                }
            ))
            .map_err(|_| "parse_error")?;
        let config = json!({"mode":"speedbinb_f","s":s,"u":u});
        image.set_fragment(Some(&format!("koma-speedbinb={}", config)));
        out.push(image_request(image.as_str())?);
    }
    Ok(out)
}
fn image_envelope(v: &Value, r: &[u8]) -> Result<Value> {
    let input = args_id(v, "url")?;
    let raw = image_request(input)?;
    let mut url = Url::parse(&raw).map_err(|_| "invalid_request")?;
    let mut out = json!({"url":raw,"headers":{"Referer":format!("{BASE}/"),"Accept":"image/jpeg,image/png,image/webp"}});
    if let Some(fragment) = url.fragment() {
        let raw = fragment
            .strip_prefix("koma-speedbinb=")
            .ok_or("invalid_request")?;
        let decoded = decode_fragment(raw)?;
        let cfg: Value = serde_json::from_str(&decoded).map_err(|_| "invalid_request")?;
        if cfg["mode"] != "speedbinb_f"
            || !cfg["s"].as_str().is_some_and(|s| s.starts_with("=8-8-4-"))
            || !cfg["u"].as_str().is_some_and(|s| s.starts_with("=8-8+4-"))
        {
            return Err("invalid_request");
        }
        if !koma_source_sdk::source_protocol::feature(r, b"source_required_image_decode_wasm_v1") {
            return Err("unsupported");
        }
        url.set_fragment(None);
        out["url"] = json!(url.as_str());
        out["requiredImageDecode"] = json!({"kind":"wasm_image_v1","pixels":cfg.to_string()});
    }
    Ok(out)
}
fn decode_fragment(s: &str) -> Result<String> {
    let mut b = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err("invalid_request");
            }
            let hex = |x: u8| -> Option<u8> {
                match x {
                    b'0'..=b'9' => Some(x - b'0'),
                    b'a'..=b'f' => Some(x - b'a' + 10),
                    b'A'..=b'F' => Some(x - b'A' + 10),
                    _ => None,
                }
            };
            b.push(
                hex(bytes[i + 1]).ok_or("invalid_request")? * 16
                    + hex(bytes[i + 2]).ok_or("invalid_request")?,
            );
            i += 3;
        } else {
            b.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(b).map_err(|_| "invalid_request")
}
