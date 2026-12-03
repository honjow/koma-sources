#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.playmatehunter.koma",
    name: "Playmate Hunter",
    language: "all",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "Playboy centerfolds sit alongside themed shoots from different eras, with multiple photo sets often featuring the same model. Gallery titles are mostly in English. Adults only.",
    content_rating: "nsfw",
};
const BASE: &str = "https://pmatehunter.com";
const IMAGE_HOST: &str = "cdn.pmatehunter.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
// Keep the shared implementation for requests and override this source's exported browse policy.
macro_rules! export_source {
    () => {
        mod exports {
            use super::*;

            const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
                filters: false,
                ..super::SOURCE_CAPS
            };

            fn run_get_listings(request: &[u8]) -> u32 {
                output(request, "get_listings", (|| {
                    port::input(request)?;
                    let mut listings = alloc::vec![json!({
                        "id": "popular", "kind": "popular", "name": label(request, POPULAR_KEY)?,
                        "supportsPaging": true, "supportsFilters": false
                    })];
                    if HAS_LATEST {
                        listings.push(json!({
                            "id": "latest", "kind": "latest", "name": label(request, "listing.latest")?,
                            "supportsPaging": true, "supportsFilters": false
                        }));
                    }
                    Ok(json!({"listings": listings}))
                })())
            }

            // The Masonry endpoint applies tags, quality and order only without a keyword.
            fn run_get_filters(request: &[u8]) -> u32 {
                output(request, "get_filters", port::input(request).map(|_| {
                    json!({"filters": [], "useSearchForFilters": false})
                }))
            }
            koma_source_sdk::koma_source_exports!(@common "playmatehunter");
        }
    };
}
include!("../../masonry_hunter.rs");
