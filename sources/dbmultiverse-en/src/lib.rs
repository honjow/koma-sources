#![no_std]
const ID: &str = "com.dragonballmultiverse.en.koma";
const NAME: &str = "Dragon Ball Multiverse (English)";
const LANG: &str = "en";
const BASE: &str = "https://www.dragonball-multiverse.com";
const DESCRIPTION: &str = "The English edition of Dragon Ball Multiverse follows a tournament between divergent Dragon Ball Z timelines. Read the creator site’s main comic and HD color edition; text fanfiction is excluded.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "dbmultiverse_en");};}
include!("runtime.rs");
include!("protocol.rs");
