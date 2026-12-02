#![no_std]
const ID: &str = "com.dennomavo.ja.koma";
const NAME: &str = "電脳マヴォ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://mavo.takekuma.jp";
const CLIENT: &str = "Koma-Source-dennomavo-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "Alternative online manga magazine founded and edited by Kentaro Takekuma, featuring free experimental, offbeat and creator-driven serials and shorts outside mainstream commercial molds.";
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
        koma_source_sdk::koma_source_exports!("dennomavo_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
