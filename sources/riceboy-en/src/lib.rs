#![no_std]
const ID: &str = "com.riceboy.en.koma";
const NAME: &str = "Rice-Boy.com";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.rice-boy.com";
const CLIENT: &str = "Koma-Source-riceboy/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_riceboy";
const DESCRIPTION: &str = "A tiny wanderer is drawn into a prophecy in Rice Boy, while a nomadic girl faces an expanding empire in Vattu. Evan Dahm’s completed English-language fantasies set in Overside appear alongside his separate long-form comic 3rd Voice.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "riceboy_en");};}
include!("runtime.rs");
include!("protocol.rs");
