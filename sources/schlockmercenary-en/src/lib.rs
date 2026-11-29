#![no_std]
const ID: &str = "com.schlockmercenary.en.koma";
const NAME: &str = "Schlock Mercenary";
const LANG: &str = "en";
const BASE: &str = "https://www.schlockmercenary.com";
const DESCRIPTION: &str = "Howard Tayler’s Schlock Mercenary follows Tagon’s Toughs through comic interstellar misadventures. This edition organizes the 2000–2020 daily serial into the creator’s twenty books, excluding later merchandise announcements.";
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
