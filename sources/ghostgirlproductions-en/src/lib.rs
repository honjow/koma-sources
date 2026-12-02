#![no_std]
const ID: &str = "com.ghostgirlproductions.en.koma";
const NAME: &str = "GhostGirl Productions";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.ghostgirlproductions.com";
const CLIENT: &str = "Koma-Source-ghostgirlproductions-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Whitney Curry photographs cosplay up close and on competition stages. Her portraits linger on costume details, while convention shots catch the energy of performing live.";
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
            "ghostgirlproductions_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
