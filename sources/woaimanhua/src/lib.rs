#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

#[path = "../../mobile_book_site.rs"]
mod book_site;
#[path = "../../port_support.rs"]
mod port_support;

struct SourceSite(book_site::Site);

impl core::ops::Deref for SourceSite {
    type Target = book_site::Site;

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

const SITE: SourceSite = SourceSite(book_site::Site {
    mirrors: &["https://www.woimh.com"],
    work_prefix: "/book/",
    kind: book_site::Kind::Woai,
});
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.woaimanhua.koma",
    name: "我爱漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "Koma",
    description: "我愛漫畫很適合找女主視角的韓式奇幻戀愛。有人穿成故事裡的惡女，有人連自己在和皇帝秘密戀愛都不知道，喜歡宮廷誤會和身分反轉可以來這裡挑。",
    content_rating: "safe",
};
const SOURCE_CAPS: SourceCapabilities = book_site::CAPABILITIES;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
koma_source_sdk::koma_source_buffers! {
    payload:1024*1024, http_out:4*1024*1024, body:3*1024*1024, http_req:4096, scratch:8192,
}
koma_source_sdk::koma_source_helpers!();
book_site::operations!("woaimanhua");
