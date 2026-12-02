#![no_std]
const ID: &str = "com.fetistov.en.koma";
const NAME: &str = "Ruslan Fetistov";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://fetistov.com";
const CLIENT: &str = "Koma-Source-fetistov-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Ruslan Fetistov turns cosplay into cinematic stills. Dramatic lighting and digital effects build on costumes and props, putting game and fantasy characters back in their worlds.";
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
        koma_source_sdk::koma_source_exports!("fetistov_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
