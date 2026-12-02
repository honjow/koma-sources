#![no_std]
const ID: &str = "com.comicporta.ja.koma";
const NAME: &str = "COMICポルタ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://comic-porta.com";
const CLIENT: &str = "Koma-Source-comicporta-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "COMIC Porta is a Japanese web manga magazine from East Press. It publishes slice-of-life and fantasy serials, some of which appear in collected volumes.";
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
