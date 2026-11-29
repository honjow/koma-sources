#![no_std]
const ID: &str = "com.foxtrot.en.koma";
const NAME: &str = "FoxTrot";
const LANG: &str = "en";
const BASE: &str = "https://foxtrot.com";
const DESCRIPTION: &str = "Bill Amend’s FoxTrot follows the Fox family through everyday life, school and geeky mischief. This edition contains the creator site’s free Sunday strips and early archival comics, one self-contained strip per entry; news and book promotions are excluded.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "foxtrot_en");};}
include!("runtime.rs");
include!("protocol.rs");
