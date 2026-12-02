#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.femjoyhunter.koma",name:"Femjoy Hunter",language:"all",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"Femjoy Hunter collects adult art portraits by model. Soft natural light, window-side settings and outdoor scenes give the sets a quiet, candid feel.",content_rating:"nsfw"};
const BASE: &str = "https://www.femjoyhunter.com";
const IMAGE_HOST: &str = "cdn.femjoyhunter.com";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const HAS_LATEST: bool = true;
const POPULAR_KEY: &str = "listing.popular";
#[macro_use]
#[path = "catalogue_exports.rs"]
mod catalogue;
macro_rules! export_source {
    () => {
        export_photo_catalogue!("femjoyhunter");
    };
}
include!("../../masonry_hunter.rs");
