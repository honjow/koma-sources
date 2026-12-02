#![no_std]
const ID: &str = "com.thevariant.en.koma";
const NAME: &str = "The Variant";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.the-variant.com";
const CLIENT: &str = "Koma-Source-thevariant-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "The Variant puts a different cosplayer in the spotlight each month, using costume, expression and setting to show their take on a character.";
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
        koma_source_sdk::koma_source_exports!("thevariant_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
