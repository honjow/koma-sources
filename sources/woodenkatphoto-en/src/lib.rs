#![no_std]
const ID: &str = "com.woodenkatphoto.en.koma";
const NAME: &str = "Wooden Kat Photo";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.woodenkatphoto.com";
const CLIENT: &str = "Koma-Source-woodenkatphoto-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "From Fan Expo Canada to Star Wars Celebration Japan, Wooden Kat uses lighting and composition to make armor, props and poses tell a character's story.";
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
        koma_source_sdk::koma_source_exports!("woodenkatphoto_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
