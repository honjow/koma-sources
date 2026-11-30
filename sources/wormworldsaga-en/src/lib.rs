#![no_std]
const ID: &str = "com.wormworldsaga.en.koma";
const NAME: &str = "The Wormworld Saga";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.wormworldsaga.com";
const CLIENT: &str = "Koma-Source-wormworldsaga-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_wws";
const DESCRIPTION: &str = "Daniel Lieske’s fantasy follows Jonas through a painting in his grandmother’s attic into another world. The official English chapters and anniversary specials are free to read.";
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
        koma_source_sdk::koma_source_exports!("wormworldsaga_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
