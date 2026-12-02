#![no_std]
const ID: &str = "com.hrcmcomics.zh.hant.koma";
const NAME: &str = "高灘地四格漫畫";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.hrcm.ntpc.gov.tw";
const CLIENT: &str = "Koma-Source-hrcmcomics-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "新北市把辰光橋的約會、五股濕地的候鳥和樹林沐心池的小魚畫成四格。跟著簡筆角色閒逛，也能認識家門口的河濱生態。";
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
