#![no_std]
const ID: &str = "com.propsops.th.koma";
const NAME: &str = "Props&Ops Cosplay Site";
const LANG: &str = "th";
const LANG_BYTES: &[u8] = b"th";
const BASE: &str = "https://propsops.com";
const CLIENT: &str = "Koma-Source-propsops-th/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_propsops_th";
const DESCRIPTION: &str = "Years of Thai cosplay photography, from convention contests and group portraits to the handmade props the community photographed in its early years.";
const RATING: &str = "safe";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("propsops_th", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
