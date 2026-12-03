#![no_std]
const ID: &str = "com.tatamicomic.zh.koma";
const NAME: &str = "四畳半漫画馆";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://tatamicomic.org";
const CLIENT: &str = concat!("Koma-Source-tatamicomic-zh/", env!("CARGO_PKG_VERSION"));
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "四畳半汉化组译过的日漫，从独立短篇到仍在逐话更新的连载，都能在这里读到简体中文版，也有已经完结的作品。部分故事含打斗或成熟题材。";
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
        koma_source_sdk::koma_source_exports!("tatamicomic_zh", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
