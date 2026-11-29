#![no_std]
const ID: &str = "com.buttersafe.en.koma";
const NAME: &str = "Buttersafe";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.buttersafe.com";
const CLIENT: &str = "Koma-Source-buttersafe/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_buttersafe";
const DESCRIPTION: &str = "Alex Culang and Raynato Castro’s Buttersafe pairs absurd situations with unexpected endings. This edition includes creator-site comics such as Turkey and Friends and Sleeping Alone, together with their original notes, excluding news posts.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "buttersafe_en");};}
include!("runtime.rs");
include!("protocol.rs");
