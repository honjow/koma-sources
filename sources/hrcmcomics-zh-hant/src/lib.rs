#![no_std]
const ID: &str = "com.hrcmcomics.zh.hant.koma";
const NAME: &str = "高灘地四格漫畫";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.hrcm.ntpc.gov.tw";
const CLIENT: &str = "Koma-Source-hrcmcomics-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "辰光橋上的約會、五股濕地裡的候鳥和樹林沐心池的小魚，都被畫進四格漫畫。新北市高灘地工程管理處用這些短篇講身邊的河濱景觀與濕地生態。";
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
            "hrcmcomics_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
