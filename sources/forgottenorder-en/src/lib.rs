#![no_std]
const ID: &str = "com.forgottenorder.en.koma";
const NAME: &str = "The Forgotten Order";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.forgottenordercomic.com";
const CLIENT: &str = "Koma-Source-forgottenorder-en/0.1.0";
const DESCRIPTION: &str = "The Forgotten Order is an English-language fantasy webcomic begun by Christy in 2011. Told in books and chapters, it follows the witch Trystan and a cursed bone doll as they investigate their past.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("forgottenorder_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
