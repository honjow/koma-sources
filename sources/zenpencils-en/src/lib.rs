#![no_std]
const ID: &str = "com.zenpencils.en.koma";
const NAME: &str = "Zen Pencils";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.zenpencils.com";
const CLIENT: &str = "Koma-Source-zenpencils-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_zp";
const DESCRIPTION: &str = "An Australian cartoonist turns lines from writers and scientists into short visual stories, giving courage, curiosity and creative anxiety faces of their own.";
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
        koma_source_sdk::koma_source_exports!("zenpencils_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
