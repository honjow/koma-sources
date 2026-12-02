#![no_std]
const ID: &str = "com.ichigokitty.en.koma";
const NAME: &str = "Ichigokitty Cosplay";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.ichigokitty.com";
const CLIENT: &str = "Koma-Source-ichigokitty-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Ichigokitty transforms in front of the camera, from Evangelion’s bold colors to the stage costumes of The Idolmaster, with a different approach to each character.";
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
        koma_source_sdk::koma_source_exports!("ichigokitty_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
