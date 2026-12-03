#![no_std]
const ID: &str = "com.fantuanmanhua.zh.hant.koma";
const NAME: &str = "飯糰漫畫";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://earl123.com";
const CLIENT: &str = "Koma-Source-fantuanmanhua-zh-hant/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_fantuanmanhua_zh_hant";
const DESCRIPTION: &str = "Grandma Is Back! turns the family home into a ghost story. The collection also includes school romances and standalone shorts. Some works have mature content, and some chapters require VIP access.";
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
            "fantuanmanhua_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
