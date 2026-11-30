#![no_std]
const ID: &str = "com.atomicrobo.en.koma";
const NAME: &str = "Atomic Robo";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.atomic-robo.com";
const CLIENT: &str = "Koma-Source-atomicrobo-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_ar";
const DESCRIPTION: &str = "Brian Clevinger and Scott Wegener’s science adventure follows Tesla’s robot across decades of strange investigations. The official main series is organized by volume and issue.";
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
        koma_source_sdk::koma_source_exports!("atomicrobo_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
