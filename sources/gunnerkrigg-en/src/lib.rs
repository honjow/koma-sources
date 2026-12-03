#![no_std]
const ID: &str = "com.gunnerkrigg.en.koma";
const NAME: &str = "Gunnerkrigg Court";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.gunnerkrigg.com";
const CLIENT: &str = "Koma-Source-gunnerkrigg-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_gkc";
const DESCRIPTION: &str = "Outside a boarding school populated by robots and mythical creatures lies a forest steeped in old secrets—Tom Siddell’s long-running science-fantasy follows Antimony as she unravels the mysteries of both worlds.";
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
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("gunnerkrigg_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
