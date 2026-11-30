#![no_std]
const ID: &str = "com.zerostudio.zh.hant.koma";
const NAME: &str = "0% Studio 漫畫書架";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://0studiohk.com";
const CLIENT: &str = "Koma-Source-zerostudio-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "香港獨立漫畫書架，包括《三國演義》《聊齋志異》的改編和原創奇幻《星座宮神話》。";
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
            "zerostudio_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
