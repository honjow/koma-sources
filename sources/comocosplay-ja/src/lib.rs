#![no_std]
const ID: &str = "com.comocosplay.ja.koma";
const NAME: &str = "ComoCosplay";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://comocosplay.themedia.jp";
const CLIENT: &str = concat!("Koma-Source-comocosplay-ja/", env!("CARGO_PKG_VERSION"));
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Japanese cosplayer Como makes costumes and props and documents them in a personal photo archive. The sets range from at-home costume tests to studio shoots, often with notes on the location and photographer.";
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
        koma_source_sdk::koma_source_exports!("comocosplay_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
