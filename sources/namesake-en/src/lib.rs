#![no_std]
const ID: &str = "com.namesake.en.koma";
const NAME: &str = "Namesake";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.namesakecomic.com";
const CLIENT: &str = "Koma-Source-namesake/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = false;
const ORDER_KEY: &str = "chapterOrder_namesake";
const DESCRIPTION: &str = "Isabelle Melançon and Megan Lavey-Heaton’s Namesake follows sisters Emma and Elaine through fairy-tale worlds. This edition preserves the creator site’s reading order, including the main story and public extras, excluding store and Patreon exclusives.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "namesake_en");};}
include!("runtime.rs");
include!("protocol.rs");
