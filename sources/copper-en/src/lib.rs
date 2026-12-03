#![no_std]
const ID: &str = "com.copper.en.koma";
const NAME: &str = "Copper";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.boltcityproductions.com";
const CLIENT: &str = "Koma-Source-copper-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = false;
const ORDER_KEY: &str = "chapterOrder_cp";
const DESCRIPTION: &str = "Copper and Fred, his talking dog, can go from chatting to stumbling into an adventure in no time. Kazu Kibuishi draws the places they discover in self-contained, full-color stories.";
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
        koma_source_sdk::koma_source_exports!("copper_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
