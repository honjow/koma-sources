#![no_std]
const ID: &str = "com.cospix.en.koma";
const NAME: &str = "Cospix";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://cospix.net";
const CLIENT: &str = "Koma-Source-cospix-en/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Photographers and cosplayers left a community archive of their collaborations, from candid moments at North American conventions to character portraits staged on location away from the show floor.";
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
        koma_source_sdk::koma_source_exports!("cospix_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
