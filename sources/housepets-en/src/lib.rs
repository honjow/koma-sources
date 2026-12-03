#![no_std]
const ID: &str = "com.housepets.en.koma";
const NAME: &str = "Housepets!";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://rickgriffinstudios.com";
const CLIENT: &str = "Koma-Source-housepets-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_housepets";
const DESCRIPTION: &str = "Peanut the dog and Grape the cat drop by and bicker, and small pet problems soon turn into big comic mishaps. This collection follows the main run of Rick Griffin’s Housepets!";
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
        koma_source_sdk::koma_source_exports!("housepets_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
