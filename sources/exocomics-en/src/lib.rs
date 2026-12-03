#![no_std]
const ID: &str = "com.exocomics.en.koma";
const NAME: &str = "Extra Ordinary";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.exocomics.com";
const CLIENT: &str = "Koma-Source-exocomics-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_exo";
const DESCRIPTION: &str = "A spell of rain outside the window can tip an ordinary day with a cat into fantasy. New Zealand cartoonist Li Chen draws life with her cat in soft lines, leaving a little room for the strange.";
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
        koma_source_sdk::koma_source_exports!("exocomics_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
