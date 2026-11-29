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
const ID: &str = "com.ganma.ja.koma";
const NAME: &str = "GANMA!";
const LANG: &str = "ja";
const DESCRIPTION: &str = "GANMA! publishes Japanese original serials such as Zenyou Shimabukuro’s medical-memoir comedy 腸よ鼻よ, alongside a catalog of completed series. This edition reads the publisher’s publicly available web episodes.";
const BASE: &str = "https://ganma.jp";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "ganma_ja");};}
include!("runtime.rs");
include!("protocol.rs");
