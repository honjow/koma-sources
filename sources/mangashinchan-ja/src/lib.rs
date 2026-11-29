#![no_std]
const ID: &str = "com.mangashinchan.ja.koma";
const NAME: &str = "まんがクレヨンしんちゃん.com";
const LANG: &str = "ja";
const BASE: &str = "https://manga-shinchan.com";
const DESCRIPTION: &str = "Futabasha’s official Crayon Shin-chan site publishes daily manga alongside New Crayon Shin-chan and Hiroshi Nohara’s lunchtime adventures. Read the episodes that the publisher makes freely available.";
const POPULAR_PAGED: bool = false;
const LATEST_PAGED: bool = false;
const LANG_BYTES: &[u8] = LANG.as_bytes();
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "mangashinchan_ja");};}
include!("runtime.rs");
include!("protocol.rs");
include!("speedbinb.rs");
