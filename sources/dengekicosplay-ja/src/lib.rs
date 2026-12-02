#![no_std]
const ID: &str = "com.dengekihobby.cosplay.ja.koma";
const NAME: &str = "電撃ホビーウェブ コスプレ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://hobby.dengeki.com";
const CLIENT: &str = "Koma-Source-dengekicosplay-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Dengeki Hobby’s editorial photo reports document Japan’s cosplay scene event by event, from summer and winter Comiket crowds to costumes and replica weapons at figure shows.";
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
        koma_source_sdk::koma_source_exports!("dengekicosplay_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
