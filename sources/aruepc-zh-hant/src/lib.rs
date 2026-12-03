#![no_std]
const ID: &str = "com.aruepc.zh-hant.koma";
const NAME: &str = "阿盧EPC";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://aruepc.github.io";
const CLIENT: &str = "Koma-Source-aruepc-zh-hant/0.1.1";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Taiwanese cartoonist ARUEPC’s official site publishes original comics and sample chapters in Traditional Chinese. Some works are intended for adults.";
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
