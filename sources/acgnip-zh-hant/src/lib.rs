#![no_std]
const ID: &str = "com.acgnip.zh.hant.koma";
const NAME: &str = "ACGNIP";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.acgn.hk";
const CLIENT: &str = "Koma-Source-acgnip-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "香港漫畫平台的公開連載目錄，包括鄭健和的《封神紀》和華小二繪製的《拳皇14》。";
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
        koma_source_sdk::koma_source_exports!("acgnip_zh_hant", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
