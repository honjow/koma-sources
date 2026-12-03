#![no_std]
const ID: &str = "com.namicomi.bg.koma";
const NAME: &str = "NamiComi";
const LANG: &str = "bg";
const BASE: &str = "https://namicomi.com";
const DESCRIPTION: &str = "Dystopias run by corporations and the young people who resist them stand out in NamiComi’s Bulgarian selection. It draws largely on indie comics in translation, with chapters available as the site makes them public.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "namicomi_bg");};}
include!("runtime.rs");
include!("protocol.rs");
