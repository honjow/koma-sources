#![no_std]
const ID: &str = "com.nikkangecchan.ja.koma";
const NAME: &str = "日刊月チャン";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://nikkangecchan.jp";
const CLIENT: &str = "Koma-Source-nikkangecchan-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "Nikkan Gecchan is Akita Shoten’s Japanese-language comics site associated with Monthly Shōnen Champion. It publishes original and spin-off four-panel manga.";
const RATING: &str = "safe";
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
        koma_source_sdk::koma_source_exports!("nikkangecchan_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
