#![no_std]
const ID: &str = "com.blindsprings.en.koma";
const NAME: &str = "Blindsprings";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.blindsprings.com";
const CLIENT: &str = "Koma-Source-blindsprings-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_bs";
const DESCRIPTION: &str = "Kadi Fedoruk’s color fantasy follows Princess Tamaura out of her enchanted forest and into a world changed by three centuries. Read the numbered story and its second-book prologue.";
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
        koma_source_sdk::koma_source_exports!("blindsprings_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
