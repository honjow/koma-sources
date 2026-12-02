#![no_std]
const ID: &str = "com.comicporta.ja.koma";
const NAME: &str = "COMICポルタ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://comic-porta.com";
const CLIENT: &str = "Koma-Source-comicporta-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "East Press’s COMIC Porta finds whimsy in everyday life, with giant moths as household companions and human neighbors sharing a town with yokai.";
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
        koma_source_sdk::koma_source_exports!("comicporta_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
