#![no_std]
const ID: &str = "com.aruepc.zh-hant.koma";
const NAME: &str = "阿盧EPC";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://aruepc.github.io";
const CLIENT: &str = "Koma-Source-aruepc-zh-hant/0.1.1";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Two childhood friends move in together after years apart and find they no longer know how to talk to each other. Taiwanese cartoonist ARUEPC draws their awkward reunion in the BL comic 詇虎為患 and also draws original yuri such as 樓下的姊姊. Only previews are available, and some works are for adults.";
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
