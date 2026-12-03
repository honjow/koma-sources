#![no_std]
const ID: &str = "com.webkomph.koma";
const NAME: &str = "WebKom";
const LANG: &str = "all";
const BASE: &str = "https://webkomph.com";
const DESCRIPTION: &str = "Independent Filipino creators tell neighborhood stories and school comedies in English and Tagalog, and weave local folklore into fantasy serials. There are short comics you can finish in a sitting and longer stories told chapter by chapter. Reading covers episodes made public by their creators.";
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
    content_rating: "mixed",
};
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "webkomph");};}
include!("runtime.rs");
include!("protocol.rs");
