#![no_std]
const ID: &str = "com.standstillstaysilent.en.koma";
const NAME: &str = "Stand Still. Stay Silent";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.sssscomic.com";
const CLIENT: &str = "Koma-Source-standstillstaysilent-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_ssss";
const DESCRIPTION: &str = "Ninety years after a plague brought down the old world, Sigrun and Lalli join an ill-prepared crew exploring the silent ruins beyond the surviving Nordic settlements. Minna Sundberg draws on Nordic folklore across two finished adventures in full color, with monsters, magic, and moments of horror.";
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
        koma_source_sdk::koma_source_exports!(
            "standstillstaysilent_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
