#![no_std]
const ID: &str = "com.chafumi.ja.koma";
const NAME: &str = "茶文の漫画工房";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://chafumi.com";
const CLIENT: &str = "Koma-Source-chafumi-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "A girl who wants to paint and a household spirit who moves to Tokyo are among Chafumi Touji’s characters. The solo creator draws long-form fantasy for teens as well as tales with a touch of Japanese folklore.";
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
        koma_source_sdk::koma_source_exports!("chafumi_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
