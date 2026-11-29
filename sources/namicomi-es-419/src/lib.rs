#![no_std]
const ID: &str = "com.namicomi.es-419.koma";
const NAME: &str = "NamiComi";
const LANG: &str = "es-419";
const BASE: &str = "https://namicomi.com";
const DESCRIPTION: &str = "NamiComi’s Latin American Spanish catalogue includes independent comics such as Un Héroe Deprimido and Limonada Rosada. This edition includes only safe-rated comics and anonymously readable es-419 chapters, separately from European Spanish.";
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
