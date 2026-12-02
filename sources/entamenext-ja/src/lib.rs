#![no_std]
const ID: &str = "com.entamenext.ja.koma";
const NAME: &str = "ENTAME next";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://entamenext.com";
const CLIENT: &str = "Koma-Source-entamenext-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "ENTAME next is a Japanese entertainment outlet from Tokuma Shoten covering idol groups, photobook interviews and cosplay photography.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("entamenext_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
