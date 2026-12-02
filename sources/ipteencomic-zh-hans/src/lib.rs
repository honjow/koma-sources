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
const DESCRIPTION: &str = "香港知识产权署为青少年推出的简体中文漫画。从课堂复印、网上下载谈到商标和专利，还有一组把《孙子兵法》用来讲知识产权保护的漫画。";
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
