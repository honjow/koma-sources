#![no_std]
const ID: &str = "com.skvcosplay.de.koma";
const NAME: &str = "skV-NET Cosplay";
const LANG: &str = "de";
const LANG_BYTES: &[u8] = b"de";
const BASE: &str = "https://skv-net.ch";
const CLIENT: &str = "Koma-Source-skvcosplay-de/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "A Swiss convention photography community captures cosplay catwalks, contests and portraits, from Bern’s HeroFest to smaller gatherings of fans.";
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
        koma_source_sdk::koma_source_exports!("skvcosplay_de", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
