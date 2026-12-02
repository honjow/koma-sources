#![no_std]
const ID: &str = "com.manhuacube.zh-hans.koma";
const NAME: &str = "MANHUACUBE";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://lehuo.art";
const CLIENT: &str = concat!("Koma-Source-manhuacube-zh-hans/", env!("CARGO_PKG_VERSION"));
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "随安乐活的原创漫画小站。可以追《异种族相亲档》里不同种族的相亲趣事，也可以翻翻纸书《框里框外》收录的奇想短篇。";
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
            "manhuacube_zh_hans",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
