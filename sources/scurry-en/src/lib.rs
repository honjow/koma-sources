#![no_std]
const ID: &str = "com.scurry.en.koma";
const NAME: &str = "Scurry";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.scurrycomic.com";
const CLIENT: &str = "Koma-Source-scurry-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_sc";
const DESCRIPTION: &str = "With the humans gone and his colony running out of food, a tiny mouse named Wix ventures into a forest full of dangers. Mac Smith paints the fight for survival in intricate full color. The completed original story is collected here.";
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
        koma_source_sdk::koma_source_exports!("scurry_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
