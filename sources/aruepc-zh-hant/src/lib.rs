#![no_std]
const ID: &str = "com.aruepc.zh-hant.koma";
const NAME: &str = "阿盧EPC";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://aruepc.github.io";
const CLIENT: &str = "Koma-Source-aruepc-zh-hant/0.1.1";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Traditional Chinese preview comics from Taiwanese creator ARUEPC, including 詇虎為患 and 樓下的姊姊. Some works are marked R18 by the creator.";
const RATING: &str = "explicit";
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
        koma_source_sdk::koma_source_exports!("aruepc_zh_hant", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
