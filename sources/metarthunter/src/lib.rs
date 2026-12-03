#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.metarthunter.koma",name:"Metart Hunter",language:"all",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"MetArt Hunter archives studio and outdoor portrait galleries from adult photography studios such as MetArt, organized by model and shoot series.",content_rating:"nsfw"};
const BASE: &str = "https://www.metarthunter.com";
const IMAGE_HOST: &str = "cdn.metarthunter.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
#[macro_use]
#[path = "../../femjoyhunter/src/catalogue_exports.rs"]
mod catalogue;
macro_rules! export_source {
    () => {
        export_photo_catalogue!("metarthunter");
    };
}
include!("../../masonry_hunter.rs");
