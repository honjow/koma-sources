#![no_std]
const ID: &str = "com.zerosumonline.ja.koma";
const NAME: &str = "ゼロサムオンライン";
const LANG: &str = "ja";
const BASE: &str = "https://zerosumonline.com";
const DESCRIPTION: &str = "Ichijinsha’s women’s manga catalogue pairs the misunderstandings of Bibliophile Princess with reincarnation fantasies about nobles rewriting their villainous fates.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "zerosumonline_ja");};}
include!("runtime.rs");
include!("protocol.rs");
