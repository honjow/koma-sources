#![no_std]
const ID: &str = "com.wwschannel.ja.koma";
const NAME: &str = "WWSチャンネル";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://www.wws-channel.com";
const CLIENT: &str = "Koma-Source-wwschannel-ja/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Japanese entertainment photography goes from fashion runways to idol stages and cosplay events, catching costume details and expressions under the lights.";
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
        koma_source_sdk::koma_source_exports!("wwschannel_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
