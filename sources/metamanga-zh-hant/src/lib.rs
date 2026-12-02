#![no_std]
const ID: &str = "com.metamanga.zh.hant.koma";
const NAME: &str = "漫界";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.metamanga.ai";
const CLIENT: &str = concat!("Koma-Source-metamanga-zh-hant/", env!("CARGO_PKG_VERSION"));
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_metamanga_zh_hant";
const DESCRIPTION: &str = "Taiwan’s MetaManga publishes original serials alongside shorts that show how different creators tackle the same prompt in AI-assisted comics contests. You’ll find a range of styles for teen and young-adult readers, with plenty of fresh ideas from Taiwanese comics creators.";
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
        koma_source_sdk::koma_source_exports!("metamanga_zh_hant", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
