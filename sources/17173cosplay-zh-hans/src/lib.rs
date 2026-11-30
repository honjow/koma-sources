#![no_std]
const ID: &str = "com.17173cosplay.zh-hans.koma";
const NAME: &str = "17173 Cosplay";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://news.17173.com";
const CLIENT: &str = "Koma-Source-17173cosplay-zh-hans/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "17173 游戏资讯的公开 Cosplay 专栏，收录《原神》与《五等分的花嫁》等游戏和动漫的角色摄影。";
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
            "17173cosplay_zh_hans",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
