#![no_std]
const ID: &str = "com.sleeplessdomain.en.koma";
const NAME: &str = "Sleepless Domain";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.sleeplessdomain.com";
const CLIENT: &str = "Koma-Source-sleeplessdomain-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_sd";
const DESCRIPTION: &str = "Magical girls defend an isolated city from nightly monsters. After disaster strikes their team, new bonds help them uncover the city's secrets.";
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
            "sleeplessdomain_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
