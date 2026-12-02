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
    origin: "https://comic-action.com",
    page_host: "cdn-img.comic-action.com",
    cover_hosts: &["cdn-img.comic-action.com"],
    work_prefix: "comicaction:",
    chapter_prefix: "comicaction-ch:",
    page_prefix: "comicaction-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.comicaction.ja.koma",
    name: "webアクション",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "双葉社の公式マンガサイト。「漫画アクション」作品とウェブ発のオリジナルが並び、『ダンジョンの中のひと』で迷宮の裏側をのぞいたり、新鋭作家の読切を楽しんだりできます。",
    author: "Koma source contributors",
    content_rating: "mixed",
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

// Keep the pinned upstream collection IDs, including empty legacy groups.
const COLLECTIONS: &[Collection] = &[
    (
        "serial",
        &[
            "14079602755641808866",
            "14079602755641808844",
            "14079602755641808862",
            "14079602755641808870",
            "14079602755641808869",
            "14079602755641808856",
            "14079602755641808865",
            "14079602755641808871",
            "10834108156759733726",
        ],
    ),
    ("magazine", &["10834108156759733716"]),
    ("oneshot", &["10834108156759733722"]),
    ("campaign", &["10834108156759733723"]),
];
const LISTINGS: &[&str] = &["popular", "latest", "oneshot", "magazine", "campaign"];
fn listing(args: &Value) -> Result<Vec<Value>> {
    let (ids, sort) = match args["listingId"].as_str().unwrap_or("popular") {
        "popular" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Likes),
        "latest" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Published),
        "oneshot" => (COLLECTIONS[2].1, Sort::Site),
        "magazine" => (COLLECTIONS[1].1, Sort::Site),
        "campaign" => (COLLECTIONS[3].1, Sort::Site),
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

browse::gigaviewer_exports!("comicaction_ja");
