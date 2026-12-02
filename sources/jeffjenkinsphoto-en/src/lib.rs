#![no_std]
const ID: &str = "com.jeffjenkinsphoto.en.koma";
const NAME: &str = "Jeff Jenkins Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.jeffjenkinsphotography.com";
const CLIENT: &str = "Koma-Source-jeffjenkinsphoto-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Jeff Jenkins’s personal photography portfolio features video game cosplay portraits shot in studios and on location.";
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
            "jeffjenkinsphoto_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
