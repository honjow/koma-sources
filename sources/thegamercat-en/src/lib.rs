#![no_std]
const ID: &str = "com.thegamercat.en.koma";
const NAME: &str = "The GaMERCaT";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://thegamercat.com";
const CLIENT: &str = "Koma-Source-thegamercat-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_thegamercat";
const DESCRIPTION: &str = "A black cat in a red bandanna and his friends dive into video games. Real life and game worlds collide in jokes for players and cat people alike.";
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
        koma_source_sdk::koma_source_exports!("thegamercat_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
