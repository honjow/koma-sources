#![no_std]
const ID: &str = "com.cucumberquest.en.koma";
const NAME: &str = "Cucumber Quest";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://cucumber.gigidigi.com";
const CLIENT: &str = "Koma-Source-cucumberquest-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_cq";
const DESCRIPTION: &str = "Gigi D.G.’s fantasy adventure follows bunny siblings who gather friends in the Dreamside kingdoms and confront the Nightmare Knight. The webcomic has been on hiatus since 2019.";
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
        koma_source_sdk::koma_source_exports!("cucumberquest_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
