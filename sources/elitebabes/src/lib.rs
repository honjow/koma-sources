#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.elitebabes.koma",
    name: "Elite Babes",
    language: "all",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "An adult model photography gallery spanning studio portraits and outdoor shoots. Models appear in multiple sets, making it easy to compare different teams’ lighting and framing.",
    content_rating: "nsfw",
};
const BASE: &str = "https://www.elitebabes.com";
const IMAGE_HOST: &str = "cdn.elitebabes.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
macro_rules! export_source {
    () => {
        mod exports {
            use super::*;

            fn run_get_listings(r: &[u8]) -> u32 {
                output(r, "get_listings", port::input(r).and_then(|_| {
                    Ok(json!({"listings":[
                        {"id":"popular","kind":"popular","name":label(r,POPULAR_KEY)?,"supportsPaging":true,"supportsFilters":false},
                        {"id":"latest","kind":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false}
                    ]}))
                }))
            }

            fn run_get_filters(r: &[u8]) -> u32 {
                output(r, "get_filters", port::input(r).map(|_| json!({"useSearchForFilters":false,"filters":[]})))
            }

            koma_source_sdk::koma_source_exports!(@common "elitebabes");
        }
    };
}
include!("../../masonry_hunter.rs");
