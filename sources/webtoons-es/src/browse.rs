use super::{doc, image_url, manga_route, mid, selected, Nodes};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, &'static str>;
// The original site provides these full catalogue pages. CANVAS uses its
// own pageable shelf and keyword searches keep their separate cursor chain.
const GENRES: &[(&str, &str)] = &[
    ("drama", "/es/genres/drama"),
    ("fantasy", "/es/genres/fantasy"),
    ("comedy", "/es/genres/comedy"),
    ("action", "/es/genres/action"),
    ("slice_of_life", "/es/genres/slice_of_life"),
    ("romance", "/es/genres/romance"),
    ("supernatural", "/es/genres/supernatural"),
    ("heartwarming", "/es/genres/heartwarming"),
    ("thriller", "/es/genres/thriller"),
    ("sports", "/es/genres/sports"),
    ("horror", "/es/genres/horror"),
    ("sf", "/es/genres/sf"),
    ("super_hero", "/es/genres/super_hero"),
    ("tiptoon", "/es/genres/tiptoon"),
    ("historical", "/es/genres/historical"),
    ("mystery", "/es/genres/mystery"),
];
const DAYS: &[&str] = &[
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "complete",
];
fn label(r: &[u8], key: &str) -> Result<String> {
    let c =
        koma_source_sdk::localization::Catalog::from_metadata(include_bytes!("../metadata.json"))
            .map_err(|_| "invalid localization metadata")?;
    let mut b = [0; 1024];
    c.text(
        &koma_source_sdk::runtime::Context::from_request(r),
        key,
        key,
        &mut b,
    )
    .map(String::from)
    .map_err(|_| "localization output failed")
}
fn put(v: Value) -> Result<usize> {
    let b = serde_json::to_vec(&v).map_err(|_| "payload overflow")?;
    if b.len() > super::payload_buf().len() {
        return Err("payload overflow");
    }
    super::payload_buf()[..b.len()].copy_from_slice(&b);
    Ok(b.len())
}
fn opt(r: &[u8], value: &str, key: &str) -> Result<Value> {
    Ok(json!({"value":value,"label":label(r,key)?}))
}
pub(super) fn filters(r: &[u8]) -> Result<usize> {
    let mut options = Vec::new();
    for value in ["all", "originals", "canvas"] {
        options.push(opt(r, value, &format!("option.type.{value}"))?);
    }
    put(
        json!({"filters":[{"id":"searchType","type":"select","scope":"search",
        "name":label(r,"filter.type")?,"default":"all","options":options}],"useSearchForFilters":false}),
    )
}

pub(super) fn listings(r: &[u8]) -> Result<usize> {
    let mut listings = alloc::vec![
        json!({"id":"popular","name":label(r,"listing.popular")?,"supportsPaging":true,"supportsFilters":false}),
    ];
    if super::clock_supported(r) {
        listings.push(json!({"id":"latest","name":label(r,"listing.latest")?,"supportsPaging":false,"supportsFilters":false}));
    }
    for (id, key, paging) in [
        ("originals", "option.type.originals", false),
        ("canvas", "option.type.canvas", true),
    ] {
        listings.push(
            json!({"id":id,"name":label(r,key)?,"supportsPaging":paging,"supportsFilters":false}),
        );
    }
    for day in DAYS {
        listings.push(
            json!({"id":format!("day:{day}"),"name":label(r,&format!("option.day.{day}"))?,
            "supportsPaging":false,"supportsFilters":false}),
        );
    }
    for (genre, _) in GENRES {
        listings.push(
            json!({"id":format!("genre:{genre}"),"name":label(r,&format!("option.genre.{genre}"))?,
            "supportsPaging":false,"supportsFilters":false}),
        );
    }
    put(json!({"listings":listings}))
}

pub(super) fn list(r: &[u8]) -> Result<Option<usize>> {
    let req: Value = serde_json::from_slice(r).map_err(|_| "invalid request")?;
    let id = req["args"]["listingId"].as_str().unwrap_or("popular");
    let path: String = match id {
        "popular" | "latest" => return Ok(None),
        "originals" => "/es/ranking/originals".into(),
        "canvas" => "/es/canvas/list?genreTab=ALL".into(),
        id if id.starts_with("day:") => {
            let day = &id["day:".len()..];
            if !DAYS.contains(&day) {
                return Err("invalid request");
            }
            format!("/es/originals/{day}")
        }
        id if id.starts_with("genre:") => {
            let genre = &id["genre:".len()..];
            GENRES
                .iter()
                .find(|(id, _)| *id == genre)
                .map(|(_, path)| String::from(*path))
                .ok_or("invalid request")?
        }
        _ => return Err("invalid request"),
    };
    let pn = super::page(r)?;
    let canvas = path.contains("/canvas/");
    if !canvas && pn != 1 {
        return Err("invalid page cursor");
    }
    let sep = if path.contains('?') { "&" } else { "?" };
    let url = format!("https://www.webtoons.com{path}{sep}sortOrder=MANA&page={pn}");
    let root = doc(url.as_bytes())?;
    let nodes = Nodes::get(&root, b".webtoon_list li a, .challenge_lst li a")?;
    if nodes.n == 0 {
        root.select(b".no_data, .challenge_lst, .webtoon_list")?;
    }
    let mut items = Vec::new();
    for i in 0..nodes.n {
        let card = selected(&nodes, i);
        let mut href = [0; 4096];
        let href = card.attr(b"href", &mut href)?;
        let (kind, id, path) = manga_route(href)?;
        let mut buf = [0; 8192];
        let mut n = 0;
        mid(&mut buf, &mut n, kind, id, path)?;
        let mid: String = serde_json::from_slice(&buf[..n]).map_err(|_| "invalid request")?;
        let mut title_buf = [0; 4096];
        let title_node = card.select(b".title, .subj")?;
        let title = title_node.text(&mut title_buf)?;
        let mut src = [0; 8192];
        let src = card.select(b"img")?.attr(b"src", &mut src)?;
        image_url(src)?;
        items.push(json!({"id":mid,"title":core::str::from_utf8(title).map_err(|_|"invalid UTF8")?,"cover":{"kind":"url","url":core::str::from_utf8(src).map_err(|_|"invalid UTF8")?},"contentRating":"safe"}));
    }
    let next = canvas && root.select(b".paginate a[aria-current='true'] + a").is_ok();
    Ok(Some(put(
        json!({"items":items,"page":{"hasMore":next,"nextCursor":if next{Some((pn+1).to_string())}else{None}}}),
    )?))
}
