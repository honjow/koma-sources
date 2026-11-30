#![no_std]
const ID: &str = "com.thepropertyofhate.en.koma";
const NAME: &str = "The Property of Hate";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://jolleycomics.com";
const CLIENT: &str = "Koma-Source-thepropertyofhate-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_tpoh";
const DESCRIPTION: &str = "Sarah Jolley’s fantasy comic follows a girl named Hero and a television-headed monster called RGB through a world shaped by feelings and ideas. This source collects the original English story.";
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
            "thepropertyofhate_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
