#![no_std]
const ID: &str = "com.sheziscience.zh-hant.koma";
const NAME: &str = "社子科學天地";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://shezi.org.tw";
const CLIENT: &str = "Koma-Source-sheziscience-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "How does the Moon block the Sun, and what happens before a caterpillar becomes a butterfly? In short Traditional Chinese comics, Taipei’s Shezi Culture and Education Foundation takes children from questions like these to the science behind them.";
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
        koma_source_sdk::koma_source_exports!(
            "sheziscience_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
