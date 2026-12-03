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
const DESCRIPTION: &str = "Samantha Whitten’s black cat in a red bandana loves video games and takes in Glitch, a kitten with a lot to learn about them. The English-language strips make jokes out of life on both sides of the screen. The series is on hiatus, and the archive remains readable.";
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
