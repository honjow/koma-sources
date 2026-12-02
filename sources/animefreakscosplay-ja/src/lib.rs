#![no_std]
const ID: &str = "com.animefreaks.cosplay.ja.koma";
const NAME: &str = "アニメフリークス コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://times.abema.tv";
const CLIENT: &str = "Koma-Source-animefreakscosplay-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "ABEMA’s AnimeFreaks goes from Ikebukuro Halloween to AnimeJapan with cosplay photo reports and interviews about the wigs, makeup, and props behind each look.";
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
            "animefreakscosplay_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
