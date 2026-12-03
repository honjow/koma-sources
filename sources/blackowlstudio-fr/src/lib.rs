#![no_std]
const ID: &str = "com.blackowlstudio.fr.koma";
const NAME: &str = "Black Owl Studio";
const LANG: &str = "fr";
const LANG_BYTES: &[u8] = b"fr";
const BASE: &str = "https://www.blackowlstudio.com";
const CLIENT: &str = "Koma-Source-blackowlstudio-fr/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "From World of Warcraft armor to Skull Kid from The Legend of Zelda, French duo Marie and Maël bring game designs to life in cosplay photos and document how they make the costumes and props.";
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
