#![no_std]
const ID: &str = "com.cosplaymode.ja.koma";
const NAME: &str = "COSPLAY MODE";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://cosplaymode.net";
const CLIENT: &str = "Koma-Source-cosplaymode-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Japan’s COSPLAY MODE magazine photographs character portraits at events in Nagoya and beyond, taking a close look at makeup, wigs, costumes and handmade props.";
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
        koma_source_sdk::koma_source_exports!("cosplaymode_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
