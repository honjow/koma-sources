#![no_std]
const ID: &str = "com.acgnip.zh.hant.koma";
const NAME: &str = "ACGNIP";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.acgn.hk";
const CLIENT: &str = "Koma-Source-acgnip-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str =
    "香港動漫資訊與漫畫平台，刊載《封神紀》《拳皇14》等繁體中文香港漫畫連載，並發布本地漫畫家訪談與產業資訊。";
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
