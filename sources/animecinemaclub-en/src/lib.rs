#![no_std]
const ID: &str = "com.animecinemaclub.en.koma";
const NAME: &str = "Anime Cinema Club";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.animecinemaclub.com";
const CLIENT: &str = "Koma-Source-animecinemaclub-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "The photography section of San Francisco’s Anime Cinema Club features Christopher Pang’s cosplay photography from anime screenings and Northern California festivals.";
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
        koma_source_sdk::koma_source_exports!(
            "animecinemaclub_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
