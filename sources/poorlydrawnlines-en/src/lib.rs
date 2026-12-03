#![no_std]
const ID: &str = "com.poorlydrawnlines.en.koma";
const NAME: &str = "Poorly Drawn Lines";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://poorlydrawnlines.com";
const CLIENT: &str = "Koma-Source-poorlydrawnlines/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_poorlydrawnlines";
const DESCRIPTION: &str = "Mouse, Bird, and Turtle start with an ordinary conversation. By the last panel they’ve talked themselves into something ridiculous. Reza Farazmand keeps the lines simple and the delivery deadpan in these English-language strips.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "poorlydrawnlines_en");};}
include!("runtime.rs");
include!("protocol.rs");
