#![no_std]
const ID: &str = "com.socalcosplayphotog.en.koma";
const NAME: &str = "SoCal Cosplay Photog";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://socalcosplayphotog.com";
const CLIENT: &str = "Koma-Source-socalcosplayphotog-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Southern California photographer JC spotlights Anime Expo cosplayers, getting close to the costumes, makeup and expressions that bring characters to life.";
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
            "socalcosplayphotog_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
