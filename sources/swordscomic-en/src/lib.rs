#![no_std]
const ID: &str = "com.swordscomic.en.koma";
const NAME: &str = "Swords Comic";
const LANG: &str = "en";
const BASE: &str = "https://swordscomic.com";
const DESCRIPTION: &str = "Heroes draw their swords with great ceremony, only for a pun to send the quest off course. Matthew Wills gives sword-wielding adventurers and the tiny Quest Sprout their own short strips, poking fun at familiar fantasy traditions.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "swordscomic_en");};}
include!("runtime.rs");
include!("protocol.rs");
