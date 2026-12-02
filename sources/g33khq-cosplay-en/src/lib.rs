#![no_std]
const ID: &str = "com.g33khqcosplay.en.koma";
const NAME: &str = "G33K-HQ Cosplay Galleries";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://g33khq.org";
const CLIENT: &str = "Koma-Source-g33khq-cosplay-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "At California conventions like Fanime, photographers follow the crowd from outdoor fan meetups to cosplay group shots, catching the bustle of impromptu teams and reunions.";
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
        koma_source_sdk::koma_source_exports!("g33khq_cosplay_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
