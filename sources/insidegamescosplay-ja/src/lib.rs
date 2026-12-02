#![no_std]
const ID: &str = "com.insidegames.cosplay.ja.koma";
const NAME: &str = "インサイド コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://www.inside-games.jp";
const CLIENT: &str = concat!(
    "Koma-Source-insidegamescosplay-ja/",
    env!("CARGO_PKG_VERSION")
);
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Japanese gaming outlet Inside Games photographs cosplay from Comiket to Taiwan’s Petit Fancy. Its show-floor galleries and individual profiles capture how fans bring game characters to life.";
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
            "insidegamescosplay_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
