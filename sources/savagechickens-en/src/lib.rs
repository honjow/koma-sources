#![no_std]
const ID: &str = "com.savagechickens.en.koma";
const NAME: &str = "Savage Chickens";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.savagechickens.com";
const CLIENT: &str = "Koma-Source-savagechickens/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_savagechickens";
const DESCRIPTION: &str = "A few lines on a yellow sticky note are all Doug Savage needs to set chickens and robots talking deadpan about work and office absurdities. Most of these English-language cartoons stand on their own in a single panel.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "savagechickens_en");};}
include!("runtime.rs");
include!("protocol.rs");
