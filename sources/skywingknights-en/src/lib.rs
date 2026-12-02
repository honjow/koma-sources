#![no_std]
const ID: &str = "com.skywingknights.en.koma";
const NAME: &str = "SkywingKnights Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.skywingknights.com";
const CLIENT: &str = "Koma-Source-skywingknights-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "From group shoots with Washington-area fans to convention portraits built around a single character, the gallery pairs lively cast reunions with solo images that suggest a story.";
const RATING: &str = "suggestive";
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
        koma_source_sdk::koma_source_exports!("skywingknights_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
