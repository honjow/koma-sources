#![no_std]
const ID: &str = "com.shunkan.en.koma";
const NAME: &str = "Shunkan Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.shunkan.org";
const CLIENT: &str = "Koma-Source-shunkan-en/0.1.0";
const DESCRIPTION: &str = "Shunkan hosts Frank Duenzl’s three-volume Superheroes & Cosplay portfolio, featuring cosplay photography from San Diego Comic-Con and Tokyo.";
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
        koma_source_sdk::koma_source_exports!("shunkan_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
