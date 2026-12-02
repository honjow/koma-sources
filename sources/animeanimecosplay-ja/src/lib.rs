#![no_std]
const ID: &str = "com.animeanime.cosplay.ja.koma";
const NAME: &str = "アニメ！アニメ！ コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://animeanime.jp";
const CLIENT: &str = "Koma-Source-animeanimecosplay-ja/0.1.1";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "The cosplay section of Japanese anime outlet Anime! Anime! publishes photo coverage of fan conventions, game shows, and events such as Ikebukuro Halloween.";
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
            "animeanimecosplay_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
