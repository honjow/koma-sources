#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

const SITE: Site = Site(mmlook::Site {
    desktop: "http://www.rumanhua2.com",
    mobile: "http://m.rumanhua2.com",
    legacy_work_id: true,
});

struct Site(mmlook::Site);

impl core::ops::Deref for Site {
    type Target = mmlook::Site;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Site {
    fn dispatch(&self, operation: &str, request: &[u8]) -> port_support::Result<serde_json::Value> {
        match operation {
            // The shared MMLook keyword route ignores directory filters.
            "get_listings" => {
                port_support::input(request)?;
                Ok(port_support::listing_list(false, false, false))
            }
            "get_filters" => {
                port_support::input(request)?;
                Ok(serde_json::json!({"filters":[],"useSearchForFilters":false}))
            }
            _ => self.0.dispatch(operation, request),
        }
    }

    fn chapters(
        &self,
        request: &[u8],
    ) -> koma_source_sdk::chapters::ChapterResult<'static, &'static str> {
        self.0.chapters(request)
    }
}

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.rumanhua.koma",
    name: "如漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "中國玄幻與都市故事多是逐話刊載的中文長篇。想在兩部長篇之間歇一歇，書目裡也有幾話就能看完的短漫畫。",
    content_rating: "safe",
};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[path = "../../mmlook.rs"]
mod mmlook;
#[path = "../../port_support.rs"]
mod port_support;

const SOURCE_CAPS: SourceCapabilities = mmlook::CAPABILITIES;
koma_source_sdk::koma_source_buffers! {
    payload: 1024 * 1024,
    http_out: 4 * 1024 * 1024,
    body: 3 * 1024 * 1024,
    http_req: 4096,
    scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();
mmlook::operations!("rumanhua");

mod comments;
koma_source_sdk::koma_source_comments_export!(comments::run);
