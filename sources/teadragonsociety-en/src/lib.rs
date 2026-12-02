#![no_std]
const ID: &str = "com.teadragonsociety.en.koma";
const NAME: &str = "The Tea Dragon Society";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://teadragonsociety.com";
const CLIENT: &str = "Koma-Source-teadragonsociety-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_tds";
const DESCRIPTION: &str = "A smith's apprentice rescues a tea dragon and learns to care for the little creatures that grow tea leaves. A two-time Eisner winner about craft, friendship and memory.";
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
            "teadragonsociety_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
