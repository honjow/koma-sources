#![no_std]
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
const ID: &str = "com.flamecomics.koma";
const NAME: &str = "Flame Comics";
const LANG: &str = "en";
const DESCRIPTION: &str = "A fan translation group releases Korean webtoons in English chapter by chapter. Long action-fantasy serials dominate, with plenty of apocalypse survival, dungeon crawling, and second chances at life.";
const BASE: &str = "https://flamecomics.xyz";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "flamecomics");};}
include!("runtime.rs");
include!("protocol.rs");
