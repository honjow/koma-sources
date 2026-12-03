#![no_std]
const ID: &str = "com.birdandmoon.en.koma";
const NAME: &str = "Bird and Moon";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://rosemarymosco.com";
const CLIENT: &str = "Koma-Source-birdandmoon-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_bm";
const DESCRIPTION: &str = "How do birds court, and what do pigeons feed their chicks? Naturalist Rosemary Mosco turns odd facts about wildlife and the ways animals interact into funny short comics.";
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
        koma_source_sdk::koma_source_exports!("birdandmoon_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
