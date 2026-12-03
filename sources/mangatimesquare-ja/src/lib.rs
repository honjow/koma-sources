#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use koma_source_sdk::chapters::ChapterResult;
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use serde_json::{json, Value};

#[path = "../../gigaviewer_browse.rs"]
#[allow(dead_code)]
mod browse;
#[path = "../../gigaviewer.rs"]
mod giga;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../port_catalog.rs"]
mod port_catalog;
use browse::{Collection, Sort};
use port::Result;
use port_catalog::Labels;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const METADATA: &[u8] = include_bytes!("../metadata.json");
const VIEWER: giga::Site = giga::Site {
    origin: "https://mangatime-square.com",
    page_host: "cdn-img.mangatime-square.com",
    cover_hosts: &["cdn-img.mangatime-square.com"],
    work_prefix: "mangatimesquare:",
    chapter_prefix: "mangatimesquare-ch:",
    page_prefix: "mangatimesquare-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.mangatimesquare.ja.koma",
    name: "まんがタイムスクエア",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "芳文社の『まんがタイム』『まんがホーム』『まんがタイムオリジナル』の連載が揃う。日常4コマをはじめ、夜を食べ物にする『夜の缶詰』のようなストーリー漫画も。配信元で公開中の話を読める。",
    author: "Koma source contributors",
    content_rating: "safe",
};
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    filters: true,
    settings: true,
    home: false,
    credentials: false,
    image_request: true,
};
koma_source_sdk::koma_source_buffers! {
    payload: 512 * 1024, http_out: 8 * 1024 * 1024, body: 4 * 1024 * 1024,
    http_req: 4096, scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();

const COLLECTIONS: &[Collection] = &[
    (
        "all",
        &[
            "12207421983452274168",
            "12207421983452274175",
            "12207421983452274180",
        ],
    ),
    ("mangatime", &["12207421983452274168"]),
    ("mangahome", &["12207421983452274175"]),
    ("original", &["12207421983452274180"]),
    ("extra", &["12207421983452274185"]),
];
fn listing(args: &Value) -> Result<Vec<Value>> {
    let id = args["listingId"].as_str().unwrap_or("popular");
    let (ids, sort) = match id {
        "popular" => (browse::selected(args, COLLECTIONS)?, Sort::Likes),
        "latest" => (browse::selected(args, COLLECTIONS)?, Sort::Published),
        _ => {
            let (_, ids) = COLLECTIONS
                .iter()
                .skip(1)
                .find(|(collection, _)| *collection == id)
                .ok_or("invalid_request")?;
            (*ids, Sort::Site)
        }
    };
    browse::collection(&VIEWER, ids, sort)
}

fn dispatch(operation: &str, request: &[u8], run: impl FnOnce(&Value) -> Result<Value>) -> u32 {
    port_catalog::write_localized(
        METADATA,
        request,
        operation,
        port::input(request).and_then(|input| run(&input)),
    )
}

fn run_get_listings(req: &[u8]) -> u32 {
    dispatch("get_listings", req, |_| {
        let labels = Labels::new(METADATA, req)?;
        // Individual magazine entrances replace the browse-only collection filter.
        let mut listings = browse::listings(&labels, &["popular", "latest"])?;
        let items = listings["listings"]
            .as_array_mut()
            .ok_or("internal_error")?;
        for item in items.iter_mut() {
            item["supportsFilters"] = json!(false);
        }
        for (id, _) in COLLECTIONS.iter().skip(1) {
            let key = alloc::format!("collection.{id}");
            items.push(json!({
                "id":id,"name":labels.text(&key,id)?,"supportsPaging":true,"supportsFilters":false
            }));
        }
        Ok(listings)
    })
}

fn run_get_filters(req: &[u8]) -> u32 {
    dispatch("get_filters", req, |_| {
        Ok(json!({"useSearchForFilters":false,"filters":[]}))
    })
}

fn run_search(req: &[u8]) -> u32 {
    dispatch("search", req, |input| {
        browse::search(&VIEWER, &input["args"], COLLECTIONS)
    })
}

fn run_get_manga_list(req: &[u8]) -> u32 {
    dispatch("get_manga_list", req, |input| {
        let args = &input["args"];
        browse::page(listing(args)?, &args["page"]["cursor"])
    })
}

fn run_get_manga(req: &[u8]) -> u32 {
    dispatch("get_manga", req, |input| VIEWER.detail(input))
}

fn run_get_pages(req: &[u8]) -> u32 {
    dispatch("get_pages", req, |input| VIEWER.pages(input))
}

fn run_get_image_request(req: &[u8]) -> u32 {
    dispatch("get_image_request", req, |input| {
        VIEWER.image_request(req, input)
    })
}

fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, (&'static str, alloc::string::String)> {
    VIEWER
        .chapters(req)
        .map_err(|code| (code, port_catalog::failure(METADATA, req, code)))
}

fn write_chapter_failure((code, message): (&str, alloc::string::String)) -> u32 {
    write_error("get_chapters", code, &message)
}

fn run_get_settings(req: &[u8]) -> u32 {
    dispatch("get_settings", req, |_| {
        browse::settings(&Labels::new(METADATA, req)?)
    })
}

fn run_get_home(req: &[u8]) -> u32 {
    dispatch("get_home", req, |_| Err("not_implemented"))
}

koma_source_sdk::koma_source_exports!("mangatimesquare_ja", typed_chapters, write_chapter_failure);
