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
const ID: &str = "com.theduckwebcomics.koma";
const NAME: &str = "The Duck Webcomics (Everyone)";
const LANG: &str = "en";
const DESCRIPTION: &str = "On the long-running English-language community The Duck, an indie sci-fi adventure can take years to tell, while a gag may need only a few panels. This selection of creator-published comics is limited to titles rated Everyone by The Duck.";
const BASE: &str = "https://www.theduckwebcomics.com";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "theduckwebcomics");};}
include!("runtime.rs");
include!("protocol.rs");
