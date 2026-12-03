#![no_std]
const ID: &str = "com.tntbcomics.zh.hant.koma";
const NAME: &str = "臺南財稅漫畫展";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.tntb.gov.tw";
const CLIENT: &str = "Koma-Source-tntb-comics-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "遇到假冒稅務機關的詐騙怎麼辦？電子發票又該怎麼兌獎？臺南市政府財政稅務局展出高中職組和社會組的繁中得獎漫畫，從不同角度畫出生活裡的稅務問題。";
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
            "tntb_comics_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
