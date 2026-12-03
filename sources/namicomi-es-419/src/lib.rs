#![no_std]
const ID: &str = "com.namicomi.es-419.koma";
const NAME: &str = "NamiComi";
const LANG: &str = "es-419";
const BASE: &str = "https://namicomi.com";
const DESCRIPTION: &str = "Latin American Spanish originals range from urban demon-hunting to romances that rework fairy tales. Indie comics from other languages also appear in Latin American Spanish. Read the chapters open to guests.";
const POPULAR_PAGED: bool = true;
const LATEST_PAGED: bool = true;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "namicomi_es_419");};}
include!("runtime.rs");
include!("protocol.rs");
