#![no_std]
const ID: &str = "com.tatamicomic.zh.koma";
const NAME: &str = "四畳半漫画馆";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://tatamicomic.org";
const CLIENT: &str = concat!("Koma-Source-tatamicomic-zh/", env!("CARGO_PKG_VERSION"));
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "四畳半汉化组的自家漫画馆，偏爱有奇想的作品。除了日本漫画的简中译作，也能看到华语作者登上日本漫画月刊的连载。";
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
