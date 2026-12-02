#![no_std]
const ID: &str = "com.jumprookie.ja.koma";
const NAME: &str = "ジャンプルーキー！";
const LANG: &str = "ja";
const BASE: &str = "https://rookie.shonenjump.com";
const DESCRIPTION: &str = "Read original one-shots and serials from newcomers on Shueisha’s Jump Rookie! Entries can compete for an indie serialization on Shonen Jump+, so you might discover the next breakout artist early.";
const POPULAR_PAGED: bool = false;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "jumprookie_ja");};}
include!("runtime.rs");
include!("protocol.rs");
