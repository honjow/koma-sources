#![no_std]
const ID: &str = "com.aimanga.zh-hans.koma";
const NAME: &str = "AI MANGA";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://a-i-manga.com";
const CLIENT: &str = "Koma-Source-aimanga-zh-hans/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Creators submit comics made with help from generative AI. Chinese originals appear alongside translated works from abroad, and some titles deal with mature themes.";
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
        koma_source_sdk::koma_source_exports!("aimanga_zh_hans", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
