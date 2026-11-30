#![no_std]
const ID: &str = "com.harpygee.en.koma";
const NAME: &str = "Harpy Gee";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.harpygee.com";
const CLIENT: &str = "Koma-Source-harpygee-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_hg";
const DESCRIPTION: &str = "Brianne Drouhard’s fantasy follows a young elf named Harpy and her cat Pumpkin as they find friends and adventures in the town of Podunkello.";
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
        koma_source_sdk::koma_source_exports!("harpygee_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
