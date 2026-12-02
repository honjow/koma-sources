#![no_std]
const ID: &str = "com.martinwongphoto.en.koma";
const NAME: &str = "Martin Wong Photo";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.martinwongphoto.com";
const CLIENT: &str = "Koma-Source-martinwongphoto-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "This Los Angeles photographer brings campaign lighting and composition to cosplay portraits, drawing out costume textures and expressions. Some portraits have appeared in Times Square.";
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
            "martinwongphoto_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
