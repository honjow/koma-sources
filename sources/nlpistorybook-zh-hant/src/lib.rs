#![no_std]
const ID: &str = "com.nlpistorybook.zh-hant.koma";
const NAME: &str = "圓夢繪本";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://storybook.nlpi.edu.tw";
const CLIENT: &str = concat!(
    "Koma-Source-nlpistorybook-zh-hant/",
    env!("CARGO_PKG_VERSION")
);
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "朱靜容在《會說話的洞》裡，讓冬冬在一次次嘗試中找自己的夢想。國立公共資訊圖書館的「圓夢繪本」選讀還有學生創作與地方故事，繁中圖文可以一起閱讀。";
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
            "nlpistorybook_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
