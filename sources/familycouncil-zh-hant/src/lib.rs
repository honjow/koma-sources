#![no_std]
const ID: &str = "com.familycouncil.zh.hant.koma";
const NAME: &str = "開心家庭網絡・連環漫畫";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.familycouncil.gov.hk";
const CLIENT: &str = "Koma-Source-familycouncil-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "吃團年飯、親子露營、為過節準備驚喜，畢家的日常用廣東話講出來。香港家庭議會借一家人的笑鬧，寫家長和孩子怎樣相處。";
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
            "familycouncil_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
