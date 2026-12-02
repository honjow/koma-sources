#![no_std]
const ID: &str = "com.nijiophotography.en.koma";
const NAME: &str = "Nijio Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.nijiophotography.com";
const CLIENT: &str = "Koma-Source-nijiophotography-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "A Czech photographer uses cinematic lighting and special-effects makeup to turn forests and dungeons into character worlds, catching spells and action poses in mid-motion.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!(
            "nijiophotography_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
