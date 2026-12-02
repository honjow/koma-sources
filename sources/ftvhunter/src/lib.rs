#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
 id: "com.ftvhunter.koma", name: "FTV Hunter", language: "all", version: env!("CARGO_PKG_VERSION"), api_version: "0.2", author: "Koma source contributors", description: "FTV Girls photo sets move from tentative first shoots to playful scenes in everyday settings such as a kitchen, capturing different sides of American glamour photography.", content_rating: "nsfw",
};
const BASE: &str = "https://www.ftvhunter.com";
const IMAGE_HOST: &str = "cdn.ftvhunter.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
macro_rules! export_source {
    () => {
        mod ftv_exports {
            use super::*;

            fn run_get_listings(request: &[u8]) -> u32 {
                output(request, "get_listings", port::input(request).and_then(|_| {
                    Ok(json!({"listings":[
                        {"id":"popular","kind":"popular","name":label(request,POPULAR_KEY)?,"supportsPaging":true,"supportsFilters":false},
                        {"id":"latest","kind":"latest","name":label(request,"listing.latest")?,"supportsPaging":true,"supportsFilters":false}
                    ]}))
                }))
            }

            fn run_get_filters(request: &[u8]) -> u32 {
                // The Masonry grid filters only work with an empty query.
                output(request, "get_filters", port::input(request).map(|_| {
                    json!({"filters":[],"useSearchForFilters":false})
                }))
            }

            koma_source_sdk::koma_source_exports!(@common "ftvhunter");
        }
    };
}
include!("../../masonry_hunter.rs");
