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
const DESCRIPTION: &str = "Bina’s heart turns into a little monster she calls Ayo. Other kids have gone through the same thing, and they learn to stick together as people come looking for them. Magnolia Porter Siddell’s complete main story is in English.";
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
