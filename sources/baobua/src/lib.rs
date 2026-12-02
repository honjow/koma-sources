#![no_std]
const ID: &str = "com.baobua.koma";
const NAME: &str = "BaoBua";
const LANG: &str = "all";
const LANG_BYTES: &[u8] = b"all";
const BASE: &str = "https://baobua.net";
const CLIENT: &str = "Koma-Source-baobua/0.1.1";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Browse portraits of Vietnamese entertainers and cosplay by local creators on BaoBua, or switch things up with Xiuren shoots and other Asian photo sets. Includes adult content.";
const RATING: &str = "explicit";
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
        koma_source_sdk::koma_source_exports!("baobua", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
