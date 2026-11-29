#![no_std]
const ID: &str = "com.litterboxcomics.en.koma";
const NAME: &str = "Litterbox Comics";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.litterboxcomics.com";
const CLIENT: &str = "Koma-Source-litterboxcomics-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_lb";
const DESCRIPTION: &str = "Chesca Hause turns life with two boys into Litterbox Comics, a family of cats whose parenting mishaps mingle with odd animal facts. This edition follows the public main-comic archive, preserving the original panels and captions.";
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
        koma_source_sdk::koma_source_exports!(
            "litterboxcomics_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
