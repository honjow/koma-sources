#![no_std]
const ID: &str = "com.docrat.en.koma";
const NAME: &str = "Doc Rat";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.docrat.com.au";
const CLIENT: &str = "Koma-Source-docrat-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_dr";
const DESCRIPTION: &str = "Jenner, an Australian doctor and cartoonist, has drawn Doc Rat since 2006. Rat physician Ben and his animal patients share medical puns and daily mishaps, alongside longer stories about friendship, family and caring for one another.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("docrat_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
