#![no_std]
const ID: &str = "com.schlockmercenary.en.koma";
const NAME: &str = "Schlock Mercenary";
const LANG: &str = "en";
const BASE: &str = "https://www.schlockmercenary.com";
const DESCRIPTION: &str = "Schlock, an alien who can change shape, joins Tagon’s mercenaries and goes from job to job and interstellar mess to interstellar mess. Howard Tayler mixes tactics, spacecraft technology, and dry jokes in an English-language space opera that ran daily for twenty years and ended in 2020.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "schlockmercenary_en");};}
include!("runtime.rs");
include!("protocol.rs");
