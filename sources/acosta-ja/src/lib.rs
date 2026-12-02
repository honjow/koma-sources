#![no_std]
const ID: &str = "com.acosta.ja.koma";
const NAME: &str = "acosta!";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://acosta.jp";
const CLIENT: &str = concat!("Koma-Source-acosta-ja/", env!("CARGO_PKG_VERSION"));
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_acosta_ja";
const DESCRIPTION: &str = "The official galleries of acosta!, one of Japan’s largest cosplay events. From Ikebukuro Sunshine City to a rooftop deck in Yokohama, event photographers capture costumes against the backdrop of the city.";
const RATING: &str = "safe";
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
        koma_source_sdk::koma_source_exports!("acosta_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
