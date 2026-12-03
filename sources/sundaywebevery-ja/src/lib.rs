#![no_std]
extern crate alloc;

use alloc::{collections::BTreeSet, format, vec::Vec};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use serde_json::{json, Value};

#[path = "../../gigaviewer.rs"]
mod giga;
#[path = "../../gigaviewer_browse.rs"]
#[allow(dead_code)]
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
const SITE: &str = "https://www.sunday-webry.com";
const VIEWER: giga::Site = giga::Site {
    origin: SITE,
    page_host: "cdn-img.www.sunday-webry.com",
    cover_hosts: &["cdn.www.sunday-webry.com"],
    work_prefix: "webry:",
    chapter_prefix: "webry-ch:",
    page_prefix: "webry-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.sundaywebevery.ja.koma",
    name: "サンデーうぇぶり",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "『名探偵コナン』をはじめ、小学館の『週刊少年サンデー』『ゲッサン』『月刊サンデーGX』の作品とウェブオリジナル連載が並ぶ。読めるのは一般公開中の話で、ロックされた話の閲覧条件はサンデーうぇぶりに準じる。",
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

const SERIAL: &[&str] = &[
    "3269754496454696025",
    "3269754496454696029",
    "3269754496454696030",
    "3269754496454696040",
    "3269754496454696045",
    "3269754496454696049",
    "3269754496454696050",
    "3269754496576310217",
    "3269754496454696059",
];
const ONESHOT: &[&str] = &["3269754496400962241"];
const LISTINGS: &[&str] = &["popular", "latest", "oneshot", "evening"];
const COLLECTIONS: &[Collection] = &[("serial", SERIAL), ("oneshot", ONESHOT), ("evening", &[])];

fn evening() -> Result<Vec<Value>> {
    // The official Night Sunday collection is an HTML-only directory.
    let doc = VIEWER.document(&format!("{SITE}/series/yoru-sunday"))?;
    let rows = doc.all("ul.webry-series-list li a.webry-series-item-link")?;
    if rows.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    for row in rows {
        let link = port::absolute(SITE, &row.attr("href")?)?;
        let (kind, product) = giga::product_path(SITE, &link).ok_or("parse_error")?;
        let cover = row
            .one("div.thumb-wrapper img")
            .and_then(|img| img.attr("data-src").ok())
            .filter(|raw| !raw.is_empty());
        let series = cover
            .as_deref()
            .and_then(|raw| VIEWER.series_id_from_thumbnail(raw))
            .unwrap_or_else(|| format!("{}:{product}", kind.name()));
        if seen.insert(series.clone()) {
            items.push(json!({
                "id":format!("{}{series}",VIEWER.work_prefix),
                "title":row.require("h4.series-title")?.text()?,
                "cover":VIEWER.thumbnail(cover.as_deref())?,
                "language":"ja","url":link.as_str(),
                "links":[{"kind":"source","url":link.as_str()}]
            }));
        }
    }
    Ok(items)
}

fn collection(ids: &[&str], sort: Sort) -> Result<Vec<Value>> {
    if ids.is_empty() {
        evening()
    } else {
        giga_browse::collection(&VIEWER, ids, sort)
    }
}

fn listing(args: &Value) -> Result<Vec<Value>> {
    match args["listingId"].as_str().unwrap_or("popular") {
        "popular" => collection(giga_browse::selected(args, COLLECTIONS)?, Sort::Likes),
        "latest" => collection(giga_browse::selected(args, COLLECTIONS)?, Sort::Published),
        "oneshot" => collection(ONESHOT, Sort::Site),
        "evening" => evening(),
        _ => Err("invalid_request"),
    }
}

mod browse {
    use super::{giga_browse, port_catalog::Labels, Collection, Result, Value};
    pub(crate) use giga_browse::{gigaviewer_exports, page, settings};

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

    pub(crate) fn search(
        site: &super::giga::Site,
        args: &super::Value,
        collections: &[super::Collection],
    ) -> super::Result<super::Value> {
        if args["query"].as_str().unwrap_or("").trim().is_empty()
            && crate::giga_browse::selected(args, collections)?.is_empty()
        {
            return page(super::evening()?, &args["page"]["cursor"]);
        }
        crate::giga_browse::search(site, args, collections)
    }
}

browse::gigaviewer_exports!("sundaywebevery_ja");
