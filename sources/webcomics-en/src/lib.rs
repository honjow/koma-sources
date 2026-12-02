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
const ID: &str = "com.webcomics.en.koma";
const NAME: &str = "WebComics (English selection)";
const LANG: &str = "en";
const DESCRIPTION: &str = "Manhua, manhwa and manga meet on one English-language platform. Full-color vertical layouts give each serial its own rhythm for action and comedy.";
const BASE: &str = "https://www.webcomicsapp.com";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "webcomics_en");};}
include!("runtime.rs");
include!("protocol.rs");
