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
const ID: &str = "com.hivetoons.koma";
const NAME: &str = "Hive Toon";
const LANG: &str = "en";
const DESCRIPTION: &str = "Hive Toon publishes English translations of Korean webtoons spanning school action, murim martial arts, and fantasy; selected chapters require paid unlocking on the site.";
const BASE: &str = "https://hivetoons.org";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "hivetoons");};}
include!("runtime.rs");
include!("protocol.rs");
