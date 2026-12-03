#![no_std]
const ID: &str = "com.checkplease.en.koma";
const NAME: &str = "Check, Please!";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.checkpleasecomic.com";
const CLIENT: &str = "Koma-Source-checkplease-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_cpl";
const DESCRIPTION: &str = "Check, Please! is an English-language webcomic by American cartoonist Ngozi Ukazu about coming of age and romance on a college ice hockey team.";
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
        koma_source_sdk::koma_source_exports!("checkplease_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
