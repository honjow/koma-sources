#![no_std]
const ID: &str = "com.superherogirl.en.koma";
const NAME: &str = "The Adventures of Superhero Girl";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.adventuresofsuperherogirl.com";
const CLIENT: &str = "Koma-Source-superherogirl-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_shg";
const DESCRIPTION: &str = "Beating up monsters is one thing. Paying rent is another. Faith Erin Hicks draws both sides of a young superhero’s life in black and white, and the print collection won an Eisner Award.";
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
        koma_source_sdk::koma_source_exports!("superherogirl_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
