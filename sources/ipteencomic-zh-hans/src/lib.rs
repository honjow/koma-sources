#![no_std]
const ID: &str = "com.ipteencomic.zh.hans.koma";
const NAME: &str = "知识产权Teen地・漫画系列";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://www.ip-kids.gov.hk";
const CLIENT: &str = concat!(
    "Koma-Source-ipteencomic-zh-hans/",
    env!("CARGO_PKG_VERSION")
);
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "网图能不能随手转载，商标和专利有什么区别？香港知识产权署用简体中文短漫给青少年讲身边的知识产权问题，还有借《孙子兵法》谈策略的系列。";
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
        koma_source_sdk::koma_source_exports!(
            "ipteencomic_zh_hans",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
