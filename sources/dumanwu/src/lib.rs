#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

struct SourceSite(mmlook::Site);

impl core::ops::Deref for SourceSite {
    type Target = mmlook::Site;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SourceSite {
    fn dispatch(&self, operation: &str, request: &[u8]) -> port_support::Result<serde_json::Value> {
        // The shared adapter only applies these filters on category feeds.
        // Keep its requests intact and omit those controls for this source.
        let mut result = self.0.dispatch(operation, request)?;
        match operation {
            "get_listings" => {
                if let Some(listings) = result["listings"].as_array_mut() {
                    for listing in listings {
                        listing["supportsFilters"] = serde_json::Value::Bool(false);
                    }
                }
            }
            "get_filters" => {
                result = serde_json::json!({"useSearchForFilters": false, "filters": []})
            }
            _ => {}
        }
        Ok(result)
    }
}

const SITE: SourceSite = SourceSite(mmlook::Site {
    desktop: "http://www.dumanwu1.com",
    mobile: "http://m.dumanwu1.com",
    legacy_work_id: false,
});

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.dumanwu.koma",
    name: "读漫屋",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "專注中文國產網路漫畫的連載站點，主打《萬渣朝凰》《我家大師兄腦子有坑》《我真沒想重生啊》等熱門網文改編與玄幻重生作品。",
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
mmlook::operations!("dumanwu");
