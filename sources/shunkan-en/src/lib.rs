#![no_std]
const ID: &str = "com.shunkan.en.koma";
const NAME: &str = "Shunkan Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.shunkan.org";
const CLIENT: &str = "Koma-Source-shunkan-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Frank Duenzl’s three-part Superheroes & Cosplay portfolio, from San Diego Comic-Con to street and studio portraits in Tokyo.";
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
