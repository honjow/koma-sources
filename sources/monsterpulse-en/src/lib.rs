#![no_std]
const ID: &str = "com.monsterpulse.en.koma";
const NAME: &str = "Monster Pulse";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.monster-pulse.com";
const CLIENT: &str = "Koma-Source-monsterpulse-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_mp";
const DESCRIPTION: &str = "When hearts, eyes and other body parts turn into superpowered companions, a group of kids on the run must learn to live with changes in their bodies and friendships.";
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
        koma_source_sdk::koma_source_exports!("monsterpulse_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
