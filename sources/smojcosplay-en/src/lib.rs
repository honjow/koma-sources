#![no_std]
const ID: &str = "com.smojcosplay.en.koma";
const NAME: &str = "Smoj Cosplay";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://cosplay.tjc.me.uk";
const CLIENT: &str = "Koma-Source-smojcosplay-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Smoj follows the UK cosplay scene from London to other conventions, framing costume details, group poses and chance encounters on the floor.";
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
        koma_source_sdk::koma_source_exports!("smojcosplay_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
