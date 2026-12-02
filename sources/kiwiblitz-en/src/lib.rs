#![no_std]
const ID: &str = "com.kiwiblitz.en.koma";
const NAME: &str = "Kiwi Blitz";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.kiwiblitz.com";
const CLIENT: &str = "Koma-Source-kiwiblitz-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_kb";
const DESCRIPTION: &str = "In the near future, a few teens try to become superheroes, one in a kiwi-shaped mech. American superhero energy meets the imagination of Japanese robot anime.";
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
        koma_source_sdk::koma_source_exports!("kiwiblitz_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
