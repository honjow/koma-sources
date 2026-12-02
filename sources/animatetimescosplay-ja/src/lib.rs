#![no_std]
const ID: &str = "com.animatetimes.cosplay.ja.koma";
const NAME: &str = "アニメイトタイムズ コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://www.animatetimes.com";
const CLIENT: &str = "Koma-Source-animatetimescosplay-ja/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Animate Times pairs cosplay photo reports from events such as Ultra acosta! with game-cosplay portrait interviews about how the looks came together.";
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
            "animatetimescosplay_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
