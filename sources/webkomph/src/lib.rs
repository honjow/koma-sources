#![no_std]
const ID: &str = "com.webkomph.koma";
const NAME: &str = "WebKom";
const LANG: &str = "all";
const BASE: &str = "https://webkomph.com";
const DESCRIPTION: &str = "Philippine creator-owned comics in English and Tagalog, including The Mob Prince and Unladylike. This edition covers public comics, excluding prose, videos, adult genres and episodes requiring a login confirmation.";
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
