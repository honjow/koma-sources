#![no_std]
const ID: &str = "com.daysneo.ja.koma";
const NAME: &str = "DAYS NEO";
const LANG: &str = "ja";
const BASE: &str = "https://daysneo.com";
const DESCRIPTION: &str = "New cartoonists share original one-shots and serials while they’re getting started. Kodansha launched the submission project to bring those artists together with editors from different manga publications.";
const POPULAR_PAGED: bool = true;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "daysneo_ja");};}
include!("runtime.rs");
include!("protocol.rs");
