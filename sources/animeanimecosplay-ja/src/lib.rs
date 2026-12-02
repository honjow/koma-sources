#![no_std]
const ID: &str = "com.animeanime.cosplay.ja.koma";
const NAME: &str = "アニメ！アニメ！ コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://animeanime.jp";
const CLIENT: &str = "Koma-Source-animeanimecosplay-ja/0.1.1";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "Japanese anime outlet Anime! Anime! covers cosplay on the ground at Comiket, Ikebukuro Halloween, and Tokyo Game Show. Its photo features range from close-ups of individual cosplayers to roundups of characters and costumes from the same event.";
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
