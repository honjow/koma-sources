#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use serde_json::Value;

#[path = "../../gigaviewer.rs"]
mod giga;
#[path = "../../gigaviewer_browse.rs"]
mod giga_browse;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../port_catalog.rs"]
mod port_catalog;
use giga_browse::{Collection, Sort};
use port::Result;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const METADATA: &[u8] = include_bytes!("../metadata.json");
const VIEWER: giga::Site = giga::Site {
    origin: "https://ourfeel.jp",
    page_host: "cdn-img.ourfeel.jp",
    cover_hosts: &["cdn-img.ourfeel.jp"],
    work_prefix: "ourfeel:",
    chapter_prefix: "ourfeel-ch:",
    page_prefix: "ourfeel-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.ourfeel.ja.koma",
    name: "OUR FEEL",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "シュークリームの女性マンガレーベル。蒼井まもる『ふつうの女の子』の青春の揺れや、人との関係と日々の暮らしを描くコミックエッセイがそろいます。",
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
    filters: false,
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

// 固定上游合集与当前官网核对。缺失 status 不启用 Zenon 专属策略。
const COLLECTIONS: &[Collection] = &[
    (
        "all",
        &[
            "2550668105997034151",
            "2550668105997034166",
            "2550912965173938828",
            "2550668105997034155",
        ],
    ),
    ("our_feel", &["2550668105997034151"]),
    ("sns", &["2550668105997034166"]),
    ("oneshot", &["2550668105997034159"]),
    ("guest", &["2550912965173938828"]),
    ("completed", &["2550668105997034155"]),
];
const LISTINGS: &[&str] = &["popular", "latest"];
fn listing(args: &Value) -> Result<Vec<Value>> {
    let (ids, sort) = match args["listingId"].as_str().unwrap_or("popular") {
        "popular" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Likes),
        "latest" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Published),
        _ => return Err("invalid_request"),
    };
    giga_browse::collection(&VIEWER, ids, sort)
}
mod browse {
    use super::{giga_browse, port_catalog::Labels, Collection, Result, Value};
    pub(crate) use giga_browse::{gigaviewer_exports, page, search, settings};

    pub(crate) fn listings(labels: &Labels<'_>, ids: &[&str]) -> Result<Value> {
        let mut result = giga_browse::listings(labels, ids)?;
        if let Some(rows) = result["listings"].as_array_mut() {
            for row in rows {
                row["supportsFilters"] = Value::Bool(false);
            }
        }
        Ok(result)
    }

    // GigaViewer collections are used by browse and empty-query search only.
    // Keep accepting legacy requests without presenting a no-op keyword filter.
    pub(crate) fn filters(_: &Labels<'_>, _: &[Collection]) -> Result<Value> {
        Ok(serde_json::json!({"filters":[],"useSearchForFilters":false}))
    }
}

browse::gigaviewer_exports!("ourfeel_ja");
