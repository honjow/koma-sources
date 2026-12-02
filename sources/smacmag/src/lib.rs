#![no_std]
const ID: &str = "com.smacmag.koma";
const NAME: &str = "SILENT MANGA AUDITION";
const LANG: &str = "all";
const LANG_BYTES: &[u8] = b"all";
const BASE: &str = "https://www.manga-audition.com";
const CLIENT: &str = "Koma-Source-smacmag/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Award winners from Japan’s international Silent Manga Audition tell whole stories in a few pages through expressions, movement, and paneling that need no translation.";
const RATING: &str = "safe";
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
        koma_source_sdk::koma_source_exports!("smacmag", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
