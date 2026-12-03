#![no_std]
const ID: &str = "com.upcomingconsphotos.en.koma";
const NAME: &str = "UpcomingCons Convention Photos";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://upcomingcons.com";
const CLIENT: &str = "Koma-Source-upcomingconsphotos-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Cosplayers, convention floor activity, and impromptu group portraits fill public albums from different years of North American anime and pop culture events. Album labels are generally in English, and some outfits are revealing.";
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
            "upcomingconsphotos_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
