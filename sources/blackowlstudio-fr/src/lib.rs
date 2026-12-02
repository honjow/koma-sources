#![no_std]
const ID: &str = "com.blackowlstudio.fr.koma";
const NAME: &str = "Black Owl Studio";
const LANG: &str = "fr";
const LANG_BYTES: &[u8] = b"fr";
const BASE: &str = "https://www.blackowlstudio.com";
const CLIENT: &str = "Koma-Source-blackowlstudio-fr/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Marie et Maël donnent vie aux armures de Warcraft et à Skull Kid de Zelda. Les portraits en costume et les étapes de fabrication révèlent leur savoir-faire.";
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
        koma_source_sdk::koma_source_exports!("blackowlstudio_fr", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
