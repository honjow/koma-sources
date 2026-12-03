#![no_std]
const ID: &str = "com.girlsnews.ja.koma";
const NAME: &str = "GirlsNews";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://www.girlsnews.tv";
const CLIENT: &str = "Koma-Source-girlsnews-ja/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "Idol groups take to small theater stages and release new singles, while voice actors meet fans to present their latest photo books. GirlsNews covers these events in words and pictures and also publishes swimsuit photography.";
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
        koma_source_sdk::koma_source_exports!("girlsnews_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
