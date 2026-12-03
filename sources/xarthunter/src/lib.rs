#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.xarthunter.koma",
    name: "XArt Hunter",
    language: "all",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "X-Art’s public adult photo sets follow one model or shoot through a series of still images, often using indoor settings and soft lighting. Album titles are generally in English. For adults only.",
    content_rating: "nsfw",
};
const BASE: &str = "https://www.xarthunter.com";
const IMAGE_HOST: &str = "cdn.xarthunter.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
macro_rules! export_source {
    () => {
        mod exports {
            use super::*;

            // The shared adapter applies quality, tags and order only to empty-query
            // requests. Keep accepting those requests through its existing search handler.
            fn run_get_filters(r: &[u8]) -> u32 {
                output(
                    r,
                    "get_filters",
                    port::input(r).map(|_| json!({"filters":[],"useSearchForFilters":false})),
                )
            }

            fn run_get_listings(r: &[u8]) -> u32 {
                output(
                    r,
                    "get_listings",
                    (|| {
                        port::input(r)?;
                        Ok(json!({"listings":[
                            {"id":"popular","kind":"popular","name":label(r,POPULAR_KEY)?,"supportsPaging":true,"supportsFilters":false},
                            {"id":"latest","kind":"latest","name":label(r,"listing.latest")?,"supportsPaging":true,"supportsFilters":false}
                        ]}))
                    })(),
                )
            }

            koma_source_sdk::koma_source_exports!(@common "xarthunter");
        }
    };
}
include!("../../masonry_hunter.rs");
