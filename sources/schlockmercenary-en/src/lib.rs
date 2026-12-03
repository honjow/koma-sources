#![no_std]
const ID: &str = "com.schlockmercenary.en.koma";
const NAME: &str = "Schlock Mercenary";
const LANG: &str = "en";
const BASE: &str = "https://www.schlockmercenary.com";
const DESCRIPTION: &str = "Schlock Mercenary is an English-language science fiction webcomic by Howard Tayler about an interstellar mercenary company. It ran daily for twenty years.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "schlockmercenary_en");};}
include!("runtime.rs");
include!("protocol.rs");
