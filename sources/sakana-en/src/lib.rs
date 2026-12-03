#![no_std]
const ID: &str = "com.sakana.en.koma";
const NAME: &str = "Sakana";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.sakana-comic.com";
const CLIENT: &str = "Koma-Source-sakana-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_sak";
const DESCRIPTION: &str = "Jiro and Taro work at their uncle’s stall in Tokyo’s Tsukiji fish market, where friends, coworkers, and would-be dates are always around the next corner. Mad Rupert’s English-language workplace rom-com is aimed at teens and older readers.";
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
        koma_source_sdk::koma_source_exports!("sakana_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
