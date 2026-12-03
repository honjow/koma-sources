#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
 id: "com.joymiihub.koma", name: "Joymii Hub", language: "all", version: env!("CARGO_PKG_VERSION"), api_version: "0.2", author: "Koma source contributors", description: "Warm interiors, close-ups, and sequences of carefully framed shots give Joymii’s adult photo sets the feel of film stills. A single set often moves from wide shots to small details.", content_rating: "nsfw",
};
const BASE: &str = "https://www.joymiihub.com";
const IMAGE_HOST: &str = "cdn.joymiihub.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
#[macro_use]
#[path = "../../femjoyhunter/src/catalogue_exports.rs"]
mod catalogue;
macro_rules! export_source {
    () => {
        export_photo_catalogue!("joymiihub");
    };
}
include!("../../masonry_hunter.rs");
