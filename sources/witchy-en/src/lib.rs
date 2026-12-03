#![no_std]
const ID: &str = "com.witchy.en.koma";
const NAME: &str = "Witchy";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.witchycomic.com";
const CLIENT: &str = "Koma-Source-witchy-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_witchy";
const DESCRIPTION: &str = "In Hyalin, longer hair means stronger magic, and hair judged too long can make you an enemy of the kingdom. When conscription comes around, young witch Nyneve has to decide whether to join the guard implicated in her father’s death. Reading covers the publicly posted, numbered story pages of Ariel Slamet Ries’s English-language fantasy.";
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
        koma_source_sdk::koma_source_exports!("witchy_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
