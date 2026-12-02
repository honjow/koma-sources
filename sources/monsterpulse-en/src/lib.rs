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
const DESCRIPTION: &str = "Monster Pulse is an English-language fantasy webcomic about adolescence and friendship in a world where human organs can become independent creatures.";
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
