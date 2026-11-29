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
const ID: &str = "com.voyceme.koma";
const NAME: &str = "Voyce.Me (Originals)";
const LANG: &str = "en";
const DESCRIPTION: &str = "Voyce.Me Originals features English-language serials such as The Mad Gate and God Game. This edition focuses on the platform’s original comics, excludes prose novels and explicit adult content, and limits guest reading to the first eight unlocked entries.";
const BASE: &str = "https://www.voyce.me";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "voyceme");};}
include!("runtime.rs");
include!("protocol.rs");
