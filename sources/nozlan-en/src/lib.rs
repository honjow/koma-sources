#![no_std]
const ID: &str = "com.nozlan.en.koma";
const NAME: &str = "NoZLan";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.nozlan.com";
const CLIENT: &str = "Koma-Source-nozlan-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "NoZLan is an English-language cosplay photography portfolio featuring coverage of conventions in the Netherlands and Belgium, as well as character portraits.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("nozlan_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
