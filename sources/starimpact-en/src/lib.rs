#![no_std]
const ID: &str = "com.starimpact.en.koma";
const NAME: &str = "Star Impact";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.starimpactcomic.com";
const CLIENT: &str = "Koma-Source-starimpact-en/0.1.0";
const DESCRIPTION: &str = "Wearing the gloves of her missing idol, Aster steps into the ring in a world of superpowered boxing. She wants to climb the ranks and find out what happened to the fighter who inspired her. Jack McGee’s archive includes guest strips alongside the main story.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("starimpact_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
